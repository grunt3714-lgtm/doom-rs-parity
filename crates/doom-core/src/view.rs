//! Mode `view`: one picture from one place, without running the game
//! (`probe_view` in `ref/headless/main.c`).

use crate::{
    case::Case,
    fixed::{FRACBITS, FRACUNIT},
    fnv,
    game::Game,
    mobj::VIEWHEIGHT,
    render::Renderer,
    stop::Stop,
    tables::{Angle, ANGLETOFINESHIFT},
    video::{HEIGHT, WIDTH},
    wad::Wad,
    Failure, LoadWad,
};
use std::fmt::Write;

/// The size of the view when nobody changed it (`screenblocks`).
pub(crate) const SCREENBLOCKS: i32 = 9;

pub fn run(case: &Case, load: LoadWad) -> Result<String, Failure> {
    let iwad = case
        .first("iwad")
        .ok_or_else(|| Failure::Bad("the case names no iwad".into()))?;
    let wad = load(iwad).and_then(Wad::new).map_err(Failure::Bad)?;
    let mut out = String::new();
    // From here on an error is one that stops the original, too.
    let end = match probe_all(wad, case, &mut out) {
        Ok(()) => "END ok\n",
        Err(Stop::Unported(what)) => return Err(Failure::Unported(what)),
        Err(_) => "END error\n",
    };
    out.push_str(end);
    Ok(out)
}

/// The numbers after a directive, if there are enough.
fn numbers<const N: usize>(line: &str, word: &str) -> Option<[i32; N]> {
    let rest = line.strip_prefix(word)?.strip_prefix(' ')?;
    let numbers: Vec<i32> = rest.split_whitespace().map_while(|n| n.parse().ok()).collect();
    numbers.get(..N)?.try_into().ok()
}

fn probe_all(wad: Wad, case: &Case, out: &mut String) -> Result<(), Stop> {
    let mut renderer = Renderer::new(&wad, SCREENBLOCKS, false)?;
    let mut game = Game::new(wad)?;
    let mut screen = vec![0; WIDTH * HEIGHT];
    for line in &case.lines {
        if let Some([episode, map, skill]) = numbers(line, "map") {
            game.init_new(skill, episode, map)?;
            let _ = writeln!(out, "map {episode} {map} {skill}");
        } else if let Some([x, y, angle, things]) = numbers(line, "view") {
            place_player(&mut game, x, y, angle)?;
            if things == 0 {
                for sector in &mut game.level.sectors {
                    sector.thinglist = None;
                }
            }
            screen.fill(0);
            renderer.render_player_view(&mut game, &mut screen)?;
            let _ = writeln!(out, "view {:016x}", fnv::fnv(fnv::INIT, &screen));
        }
    }
    Ok(())
}

/// Moves the player to a place in per mille of the map's size, on the floor.
/// The angle is in 1/8192 turns.
fn place_player(game: &mut Game, x: i32, y: i32, angle: i32) -> Result<(), String> {
    let place = |all: &mut dyn Iterator<Item = i32>, part: i32| {
        let (low, high) = all.fold((i32::MAX, i32::MIN), |(l, h), v| {
            let v = v >> FRACBITS;
            (l.min(v), h.max(v))
        });
        let size = high.wrapping_sub(low);
        low.wrapping_add(size.wrapping_mul(part) / 1000)
            .wrapping_mul(FRACUNIT)
    };
    let vertexes = &game.level.vertexes;
    let x = place(&mut vertexes.iter().map(|v| v.x), x);
    let y = place(&mut vertexes.iter().map(|v| v.y), y);

    let id = game.players[game.who].mo.ok_or("there is no player")?;
    game.unset_thing_position(id);
    if let Some(mo) = game.thinkers.mobj_mut(id) {
        (mo.x, mo.y) = (x, y);
    }
    game.set_thing_position(id);
    let Some(mo) = game.thinkers.mobj_mut(id) else {
        return Err("there is no player".into());
    };
    let sector = game.level.subsectors[mo.subsector].sector;
    mo.z = game.level.sectors[sector].floorheight;
    mo.angle = (angle as Angle) << ANGLETOFINESHIFT;
    game.players[game.who].viewz = mo.z.wrapping_add(VIEWHEIGHT);
    // The weapon that starting the level raised is not in the picture.
    for psp in &mut game.players[game.who].psprites {
        psp.state = None;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    #[test]
    fn a_view_does_not_show_the_weapon() {
        let mut game = room(0, &[PLAYER]);
        game.init_new(2, 1, 1).unwrap();
        assert!(game.players[game.who].psprites[0].state.is_some());
        place_player(&mut game, 500, 500, 0).unwrap();
        assert!(game.players[game.who].psprites.iter().all(|p| p.state.is_none()));
    }

    #[test]
    fn directives_need_all_their_numbers() {
        assert_eq!(numbers("view 1 -2 3 0", "view"), Some([1, -2, 3, 0]));
        assert_eq!(numbers::<4>("view 1 2 3", "view"), None);
        assert_eq!(numbers::<3>("view 1 2 3", "map"), None);
    }
}
