//! The frame loop (`D_RunFrame` in `d_main.c`), and the modes that play a game:
//! `sim`, the state after every tic, `video`, every frame that the player sees,
//! `audio`, the samples of each, and `full`, both (`I_StartFrame` and
//! `I_FinishUpdate` in `ref/headless/main.c`). The game that a person plays
//! goes through the same loop, one `Show::frame` at a time.

use crate::{
    case::Case,
    display::Display,
    finale,
    fnv,
    game::{Game, GameState},
    mixer::SAMPLES_PER_TIC,
    sim::{state_hash, Script},
    stop::Stop,
    view::SCREENBLOCKS,
    wad::Wad,
    Failure, LoadWad,
};
use std::fmt::Write;

/// What is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Output {
    State,
    Picture,
    Sound,
    /// The picture, then the sound of each frame.
    Both,
}

pub fn run(output: Output, case: &Case, load: LoadWad) -> Result<String, Failure> {
    let iwad = case
        .first("iwad")
        .ok_or_else(|| Failure::Bad("the case names no iwad".into()))?;
    let wad = load(iwad).and_then(Wad::new).map_err(Failure::Bad)?;
    let script = Script::parse(case)?;
    let mut out = String::new();
    let end = play(wad, output, script, &mut out);
    out.push_str(ending_line(end).map_err(Failure::Unported)?);
    Ok(out)
}

fn play(wad: Wad, output: Output, script: Script, out: &mut String) -> Result<(), Stop> {
    let mut show = Show::new(wad, matches!(output, Output::Sound | Output::Both))?;
    script.start(&mut show.game)?;
    run_frames(&mut show, output, &script, out).map_err(|stop| show.game.ending(stop))
}

/// Frames and tics are numbered from 1. The tics of the script count only the
/// frames in which the game goes on, not those of a melt. In mode `sim` the
/// output has as many tics as the case says, in the others as many frames.
///
/// Every mode draws and mixes everything. Drawing marks the lines that the
/// player has seen, and a melt takes random numbers. When an effect is over its
/// channel is free for another one, and that ends the game if the game data
/// lacks it.
fn run_frames(
    show: &mut Show,
    output: Output,
    script: &Script,
    out: &mut String,
) -> Result<(), Stop> {
    show.begin()?;
    // The end pictures that are not ported change nothing in the state, unless
    // there are keys or a mouse: the time of their melt counts for the menu.
    show.skip_unported = output == Output::State && script.events.is_empty();
    let (mut frame, mut tic) = (0, 0);
    while output == Output::State || frame != script.tics {
        let goes_on = show.frame_after(|game| {
            if output == Output::State {
                // The state after the last tic.
                if tic > 0 {
                    let (prndindex, hash) = (game.random.prndindex(), state_hash(game));
                    let _ = writeln!(out, "T {tic} {prndindex} {hash:016x}");
                }
                if tic == script.tics {
                    return Ok(false);
                }
            }
            tic += 1;
            game.act_at(tic, &script.acts)?;
            Ok(true)
        })?;
        if !goes_on {
            break;
        }
        frame += 1;
        if matches!(output, Output::Picture | Output::Both) {
            show.trace_picture(frame, out);
        }
        if matches!(output, Output::Sound | Output::Both) {
            show.trace_sound(frame, out);
        }
    }
    Ok(())
}

/// A game with its screen and its sound.
pub struct Show {
    pub game: Game,
    display: Display,
    /// The samples of the last frame: left, right, left...
    pcm: [i16; SAMPLES_PER_TIC * 2],
    /// End pictures that are not ported are left out. Otherwise they stop it.
    skip_unported: bool,
}

impl Show {
    /// Without `music` it is chosen, but not played.
    pub fn new(wad: Wad, music: bool) -> Result<Show, Stop> {
        let display = Display::new(&wad, SCREENBLOCKS, false)?;
        let mut game = Game::new(wad)?;
        if music {
            game.play_music()?;
        }
        Ok(Show { game, display, pcm: [0; SAMPLES_PER_TIC * 2], skip_unported: false })
    }

    /// Starts what these arguments of the original ask for, or the title.
    pub fn start(&mut self, args: &[&str]) -> Result<(), Stop> {
        self.game.start(args)?;
        self.begin()
    }

    /// `D_DoomLoop` runs one tic before the first frame.
    fn begin(&mut self) -> Result<(), Stop> {
        self.game.sound.check()?;
        tic_with_sound(&mut self.game)
    }

    /// Goes on by one frame, 1/35 of a second. The errors say why it cannot
    /// (`Game::ending` tells what that means for the player).
    pub fn frame(&mut self) -> Result<(), Stop> {
        self.frame_after(|_| Ok(true)).map(|_| ())
    }

    /// The same. `before` comes first, unless the game stands still because the
    /// screen melts. If it returns false there is no frame, and neither is
    /// there one here.
    fn frame_after(
        &mut self,
        before: impl FnOnce(&mut Game) -> Result<bool, Stop>,
    ) -> Result<bool, Stop> {
        let Show { game, display, .. } = self;
        if !display.is_melting() {
            if !before(game)? {
                return Ok(false);
            }
            tic_with_sound(game)?;
            game.update_sounds();
            let end = game.gamestate == GameState::Finale && finale::unported(game).is_some();
            if !(end && self.skip_unported) {
                display.draw(game)?;
            }
        }
        // A melt that has just started shows its first picture at once.
        if display.is_melting() {
            display.melt(game)?;
        }
        game.clock += 1;
        game.sound.mix(&mut self.pcm);
        Ok(true)
    }

    /// Whether the screen melts. Then the next frame does not ask for events.
    pub fn is_melting(&self) -> bool {
        self.display.is_melting()
    }

    /// The 320x200 pixels, each the number of a colour.
    pub fn screen(&self) -> &[u8] {
        &self.display.screen
    }

    /// Red, green and blue of each colour.
    pub fn palette(&self) -> &[u8; 768] {
        &self.display.palette
    }

    /// The stereo samples of this frame, 44100 a second.
    pub fn samples(&self) -> &[i16] {
        &self.pcm
    }

    /// The next samples, while the picture stands still.
    pub fn sound_only(&mut self) {
        self.game.sound.mix(&mut self.pcm);
    }

    /// Writes the lines of mode `full` for the last frame.
    pub fn trace(&self, frame: i32, out: &mut String) {
        self.trace_picture(frame, out);
        self.trace_sound(frame, out);
    }

    fn trace_picture(&self, frame: i32, out: &mut String) {
        let hash = fnv::fnv(fnv::fnv(fnv::INIT, self.screen()), self.palette());
        let _ = writeln!(out, "F {frame} {hash:016x}");
    }

    fn trace_sound(&self, frame: i32, out: &mut String) {
        let hash = self.pcm.iter().fold(fnv::INIT, |h, s| fnv::fnv(h, &s.to_le_bytes()));
        let _ = writeln!(out, "A {frame} {hash:016x}");
    }
}

/// The last line of an output, or what is not ported yet.
pub fn ending_line(end: Result<(), Stop>) -> Result<&'static str, String> {
    match end {
        Ok(()) => Ok("END ok\n"),
        Err(Stop::Quit) => Ok("END quit\n"),
        Err(Stop::Fatal(_)) => Ok("END error\n"),
        Err(Stop::Unported(what)) => Err(what),
    }
}

/// A tic, with the fatal errors of what it, or an act before it, plays.
fn tic_with_sound(game: &mut Game) -> Result<(), Stop> {
    let result = game.ticker();
    game.sound.check()?;
    result
}
