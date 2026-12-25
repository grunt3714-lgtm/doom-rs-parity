//! Mode `video`: every frame that the player sees (`D_RunFrame` in `d_main.c`,
//! `I_FinishUpdate` in `ref/headless/main.c`).

use crate::{
    case::Case,
    display::Display,
    fnv,
    game::Game,
    sim::Script,
    stop::Stop,
    view::SCREENBLOCKS,
    wad::Wad,
    Failure, LoadWad,
};
use std::fmt::Write;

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

fn play(wad: Wad, script: Script, out: &mut String) -> Result<(), Stop> {
    let mut display = Display::new(&wad, SCREENBLOCKS, false)?;
    let mut game = Game::new(wad)?;
    script.start(&mut game)?;
    run_frames(&mut game, &mut display, &script, out).map_err(|stop| game.ending(stop))
}

/// Frames are numbered from 1. The tics of the script count only the frames in
/// which the game goes on, not those of a melt.
fn run_frames(
    game: &mut Game,
    display: &mut Display,
    script: &Script,
    out: &mut String,
) -> Result<(), Stop> {
    // `D_DoomLoop` runs one tic before the first frame.
    game.ticker()?;
    let (mut frame, mut tic) = (0, 0);
    while frame != script.tics {
        if display.is_melting() {
            display.melt(game)?;
        } else {
            tic += 1;
            game.act_at(tic, &script.acts)?;
            game.ticker()?;
            display.draw(game)?;
            if display.is_melting() {
                // The melt shows its first picture in the next round.
                continue;
            }
        }
        frame += 1;
        game.clock += 1;
        let hash = fnv::fnv(fnv::fnv(fnv::INIT, &display.screen), &display.palette);
        let _ = writeln!(out, "F {frame} {hash:016x}");
    }
    Ok(())
}
