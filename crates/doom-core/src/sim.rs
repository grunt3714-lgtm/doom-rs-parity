//! Mode `sim`: the state of the game after every tic (`dump_state` and
//! `I_StartFrame` in `ref/headless/main.c`).

use crate::{
    case::Case,
    finale,
    fixed::{self, FRACUNIT},
    fnv,
    game::{Game, GameAction, GameState},
    info::{MF_SHOOTABLE, NUMMOBJTYPES},
    input::{Event, Input},
    mobj::ONFLOORZ,
    display::Display,
    stop::Stop,
    tables::{finecosine, ANG180, ANGLETOFINESHIFT, FINESINE},
    thinker::Thinker,
    tick::DemoSource,
    view::SCREENBLOCKS,
    wad::Wad,
    Failure, LoadWad,
};
use std::fmt::{self, Write};

pub fn run(case: &Case, load: LoadWad) -> Result<String, Failure> {
    let iwad = case
        .first("iwad")
        .ok_or_else(|| Failure::Bad("the case names no iwad".into()))?;
    let wad = load(iwad).and_then(Wad::new).map_err(Failure::Bad)?;
    let script = Script::parse(case)?;
    let mut out = String::new();
    let end = match play(wad, script, &mut out) {
        Ok(()) => "END ok\n",
        Err(Stop::Quit) => "END quit\n",
        Err(Stop::Fatal(_)) => "END error\n",
        Err(Stop::Unported(what)) => return Err(Failure::Unported(what)),
    };
    out.push_str(end);
    Ok(out)
}

/// The directives of a case, as far as they are ported.
pub(crate) struct Script {
    pub tics: i32,
    /// The demo that is played, if the case has one of its own.
    pub demo: Option<Vec<u8>>,
    /// The arguments of the original.
    pub args: Vec<String>,
    /// Keys and mouse, by the poll that finds them.
    pub events: Vec<(i32, Event)>,
    /// What is done before a tic. Exits come before everything else.
    pub acts: Vec<(i32, Act)>,
}

/// What a case does to the game before a tic (`do_act`).
#[derive(Clone, Copy)]
pub(crate) enum Act {
    /// `spawn`: a thing of this kind, so far before the player.
    Spawn(i32, i32),
    /// `act` with HOW 3: a special for the player's sector.
    Sector(i32),
    /// `act` with another HOW: the player sets off a line with this special.
    Line {
        line: usize,
        special: i32,
        how: i32,
    },
    /// `exit`: the end of the level, or its secret end.
    Exit(bool),
    /// `kill`: everything that can be hurt but the player.
    Kill,
}

impl Script {
    pub fn parse(case: &Case) -> Result<Script, Failure> {
        let mut tics = 350;
        let mut demo = None;
        let mut args = Vec::new();
        let mut events = Vec::new();
        let mut acts = Vec::new();
        for line in &case.lines {
            let bad = || Failure::Bad(format!("bad line: {line}"));
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            let numbers: Vec<i32> = rest.split_whitespace().flat_map(str::parse).collect();
            match (word, &numbers[..]) {
                ("tics", &[n, ..]) => tics = n,
                ("demo", _) => demo = Some(hex(rest).ok_or_else(bad)?),
                ("spawn", &[tic, kind, distance, ..]) => {
                    acts.push((tic, Act::Spawn(kind, distance)));
                }
                ("act", &[tic, _, special, 3, ..]) => acts.push((tic, Act::Sector(special))),
                ("act", &[tic, line, special, how, ..]) => {
                    let line = usize::try_from(line).map_err(|_| bad())?;
                    acts.push((tic, Act::Line { line, special, how }));
                }
                ("kill", &[tic, ..]) => acts.push((tic, Act::Kill)),
                ("exit", &[tic, secret, ..]) => acts.push((tic, Act::Exit(secret != 0))),
                ("args", _) => args.extend(rest.split_whitespace().map(str::to_owned)),
                ("key", &[tic, down, code, ..]) => {
                    events.push((tic, Event::Key { code, down: down != 0 }));
                }
                ("mouse", &[tic, buttons, dx, dy, ..]) => {
                    events.push((tic, Event::Mouse { buttons, dx, dy }));
                }
                _ => {}
            }
        }
        acts.sort_by_key(|(_, act)| !matches!(act, Act::Exit(_)));
        Ok(Script { tics, demo, args, events, acts })
    }

    /// Starts the game that the case is about.
    pub fn start(&self, game: &mut Game) -> Result<(), Stop> {
        game.input = Input::new(self.events.clone());
        let args: Vec<&str> = self.args.iter().map(String::as_str).collect();
        let Some(demo) = &self.demo else {
            return game.start(&args);
        };
        if !args.is_empty() {
            return Stop::unported("a demo with other arguments");
        }
        game.single_demo = true;
        game.next_demo = DemoSource::File(demo.clone());
        game.action = GameAction::PlayDemo;
        Ok(())
    }
}

fn hex(text: &str) -> Option<Vec<u8>> {
    let digits = |pair: &[u8]| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok();
    text.as_bytes().chunks_exact(2).map(digits).collect()
}

fn play(wad: Wad, script: Script, out: &mut String) -> Result<(), Stop> {
    let mut display = Display::new(&wad, SCREENBLOCKS, false)?;
    let mut game = Game::new(wad)?;
    script.start(&mut game)?;
    // The end pictures that are not ported change nothing in the output, unless
    // there are keys or a mouse: the time of their melt counts for the menu.
    let demo_only = script.events.is_empty();
    let show = |game: &mut Game| {
        let end = game.gamestate == GameState::Finale && finale::unported(game).is_some();
        if demo_only && end {
            return Ok(());
        }
        display.show(game)
    };
    run_tics(&mut game, show, script.tics, &script.acts, out)
        .map_err(|stop| game.ending(stop))
}

/// Every tic is drawn with `show`, though nobody sees it: drawing marks the
/// lines that the player has seen, and their flags are in the output. The time
/// that a melt takes counts for the menu.
fn run_tics(
    game: &mut Game,
    mut show: impl FnMut(&mut Game) -> Result<(), Stop>,
    tics: i32,
    acts: &[(i32, Act)],
    out: &mut String,
) -> Result<(), Stop> {
    // `D_DoomLoop` runs one tic before the first frame, so the first line is
    // the state after two. The first is not drawn.
    game.ticker()?;
    let mut n = 0;
    loop {
        if n > 0 {
            let (prndindex, hash) = (game.random.prndindex(), state_hash(game));
            let _ = writeln!(out, "T {n} {prndindex} {hash:016x}");
        }
        if n == tics {
            return Ok(());
        }
        n += 1;
        game.act_at(n, acts)?;
        game.ticker()?;
        show(game)?;
    }
}

impl Game {
    /// What the script does before a tic.
    pub(crate) fn act_at(&mut self, tic: i32, acts: &[(i32, Act)]) -> Result<(), Stop> {
        let mut now = acts.iter().filter(|(t, _)| *t == tic);
        now.try_for_each(|&(_, act)| self.act(act))
    }

    /// `do_act`
    fn act(&mut self, act: Act) -> Result<(), Stop> {
        if self.gamestate != GameState::Level {
            return Ok(());
        }
        let player = self.player_mo();
        let mo = &self.thinkers[player];
        match act {
            Act::Spawn(kind, distance) => {
                let angle = mo.angle;
                let fine = (angle >> ANGLETOFINESHIFT) as usize;
                let distance = distance.wrapping_mul(FRACUNIT);
                let x = mo.x.wrapping_add(fixed::mul(distance, finecosine(fine)));
                let y = mo.y.wrapping_add(fixed::mul(distance, FINESINE[fine]));
                let id = self.spawn_mobj(x, y, ONFLOORZ, kind as usize % NUMMOBJTYPES);
                self.thinkers[id].angle = angle.wrapping_add(ANG180);
            }
            Act::Exit(true) => self.secret_exit_level(),
            Act::Exit(false) => self.exit_level(),
            Act::Kill => {
                let player = self.player_mo();
                let ids: Vec<_> = self.thinkers.iter().map(|(id, _)| id).collect();
                for id in ids {
                    let victim = self.thinkers.mobj(id);
                    if victim.is_some_and(|m| m.flags & MF_SHOOTABLE != 0 && !m.player) {
                        self.damage_mobj(id, None, Some(player), 10000)?;
                    }
                }
            }
            Act::Sector(special) => {
                let sector = self.level.subsectors[mo.subsector].sector;
                self.level.sectors[sector].special = (special % 18) as i16;
            }
            Act::Line { line, special, how } => {
                // Of the lines with a tag.
                let lines = self.level.lines.iter().enumerate();
                let tagged: Vec<_> = lines.filter(|(_, l)| l.tag != 0).map(|(i, _)| i).collect();
                if tagged.is_empty() {
                    return Ok(());
                }
                let line = tagged[line % tagged.len()];
                self.level.lines[line].special = special as i16;
                match how {
                    0 => _ = self.use_special_line(player, line, 0)?,
                    1 => self.cross_special_line(line, 0, player)?,
                    _ => self.shoot_special_line(player, line)?,
                }
            }
        }
        Ok(())
    }
}

/// `dump_state`: the hash of everything that the game goes on from.
fn state_hash(game: &Game) -> u64 {
    let mut text = String::new();
    // Writing to a string does not fail.
    let _ = dump(game, &mut text);
    fnv::fnv(fnv::INIT, text.as_bytes())
}

fn dump(game: &Game, out: &mut String) -> fmt::Result {
    let Game {
        skill,
        episode,
        map,
        leveltime,
        ..
    } = game;
    let (gamestate, paused) = (game.gamestate as i32, i32::from(game.paused));
    writeln!(out, "G {gamestate} {skill} {episode} {map} {leveltime} {paused}")?;

    let p = &game.player;
    write!(out, "P 0")?;
    let mut put = |n: i32| write!(out, " {n}");
    put(p.state as i32)?;
    put(p.health)?;
    put(p.armorpoints)?;
    put(p.armortype)?;
    put(p.readyweapon as i32)?;
    put(p.pendingweapon as i32)?;
    put(p.refire)?;
    p.ammo.into_iter().try_for_each(&mut put)?;
    p.powers.into_iter().try_for_each(&mut put)?;
    p.cards.into_iter().map(i32::from).try_for_each(&mut put)?;
    let counts = [p.killcount, p.itemcount, p.secretcount, p.damagecount, p.bonuscount];
    counts.into_iter().try_for_each(&mut put)?;
    let looks = [p.extralight, p.fixedcolormap, p.cheats, p.viewz, p.viewheight, p.bob];
    looks.into_iter().try_for_each(&mut put)?;
    for s in &p.psprites {
        let psprite = [s.state.unwrap_or(-1), s.tics, s.sx, s.sy];
        psprite.into_iter().try_for_each(&mut put)?;
    }
    writeln!(out)?;
    if game.gamestate != GameState::Level {
        return Ok(());
    }

    for (_, thinker) in game.thinkers.iter() {
        let Thinker::Mobj(m) = thinker else {
            writeln!(out, "T")?;
            continue;
        };
        write!(out, "M {} {} {} {} {}", m.kind, m.x, m.y, m.z, m.angle)?;
        write!(out, " {} {} {}", m.momx, m.momy, m.momz)?;
        write!(out, " {} {} {} {}", m.floorz, m.ceilingz, m.flags, m.health)?;
        write!(out, " {} {} {}", m.state, m.tics, m.movedir)?;
        writeln!(out, " {} {}", m.movecount, m.reactiontime)?;
    }
    for s in &game.level.sectors {
        write!(out, "S {} {}", s.floorheight, s.ceilingheight)?;
        write!(out, " {} {}", s.floorpic, s.ceilingpic)?;
        writeln!(out, " {} {}", s.lightlevel, s.special)?;
    }
    for s in &game.level.sides {
        write!(out, "D {} {}", s.textureoffset, s.rowoffset)?;
        writeln!(out, " {} {} {}", s.toptexture, s.bottomtexture, s.midtexture)?;
    }
    for l in &game.level.lines {
        writeln!(out, "L {} {}", l.flags, l.special)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::tests::{room, PLAYER},
        render::Renderer,
        video::{HEIGHT, WIDTH},
        wad::tests::build,
    };

    #[test]
    fn a_thing_without_a_picture_ends_the_game_when_it_is_drawn() {
        let maps = [0; 34 * 256];
        let lumps: [(&[u8], &[u8]); 3] =
            [(b"COLORMAP", &maps), (b"S_START", b""), (b"S_END", b"")];
        let wad = Wad::new(build(b"IWAD", &lumps)).unwrap();
        let mut renderer = Renderer::new(&wad, SCREENBLOCKS, false).unwrap();
        let mut game = room(0, &[PLAYER]);
        let mut demo = vec![109, 2, 1, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0];
        demo.extend([0; 4 * 9]);
        game.play_demo(demo).unwrap();

        // The first tic is not drawn. The second is, and nothing has a picture
        // here, not even the weapon. Its line is not written.
        let mut out = String::new();
        let stop = {
            let mut screen = vec![0; WIDTH * HEIGHT];
            let view = |game: &mut Game| {
                renderer.render_player_view(game, &mut screen).map_err(Stop::from)
            };
            run_tics(&mut game, view, 5, &[], &mut out).unwrap_err()
        };
        assert!(matches!(&stop, Stop::Fatal(why) if why.contains("invalid sprite frame")));
        assert_eq!(game.ending(stop), Stop::Quit);
        assert_eq!((game.leveltime, out.as_str()), (2, ""));
    }
}
