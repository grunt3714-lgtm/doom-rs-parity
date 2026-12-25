//! The frame loop (`D_RunFrame` in `d_main.c`) and the modes that play a game:
//! `sim`, the state after every tic, `video`, every frame that the player sees,
//! `audio`, the samples of each, and `full`, both (`I_StartFrame` and
//! `I_FinishUpdate` in `ref/headless/main.c`).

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
    let end = match play(wad, output, script, &mut out) {
        Ok(()) => "END ok\n",
        Err(Stop::Quit) => "END quit\n",
        Err(Stop::Fatal(_)) => "END error\n",
        Err(Stop::Unported(what)) => return Err(Failure::Unported(what)),
    };
    out.push_str(end);
    Ok(out)
}

fn play(wad: Wad, output: Output, script: Script, out: &mut String) -> Result<(), Stop> {
    let mut display = Display::new(&wad, SCREENBLOCKS, false)?;
    let mut game = Game::new(wad)?;
    if matches!(output, Output::Sound | Output::Both) {
        game.play_music()?;
    }
    script.start(&mut game)?;
    game.sound.check()?;
    run_frames(&mut game, &mut display, output, &script, out).map_err(|stop| game.ending(stop))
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
    game: &mut Game,
    display: &mut Display,
    output: Output,
    script: &Script,
    out: &mut String,
) -> Result<(), Stop> {
    let mut pcm = [0; SAMPLES_PER_TIC * 2];
    // `D_DoomLoop` runs one tic before the first frame.
    tic_with_sound(game)?;
    let (mut frame, mut tic) = (0, 0);
    while output == Output::State || frame != script.tics {
        if display.is_melting() {
            display.melt(game)?;
        } else {
            if output == Output::State {
                // The state after the last tic.
                if tic > 0 {
                    let (prndindex, hash) = (game.random.prndindex(), state_hash(game));
                    let _ = writeln!(out, "T {tic} {prndindex} {hash:016x}");
                }
                if tic == script.tics {
                    break;
                }
            }
            tic += 1;
            game.act_at(tic, &script.acts)?;
            tic_with_sound(game)?;
            game.update_sounds();
            // The end pictures that are not ported change nothing in the state,
            // unless there are keys or a mouse: the time of their melt counts
            // for the menu.
            let end = game.gamestate == GameState::Finale && finale::unported(game).is_some();
            if !(end && output == Output::State && script.events.is_empty()) {
                display.draw(game)?;
            }
            if display.is_melting() {
                // The melt shows its first picture in the next round.
                continue;
            }
        }
        frame += 1;
        game.clock += 1;
        game.sound.mix(&mut pcm);
        if matches!(output, Output::Picture | Output::Both) {
            let hash = fnv::fnv(fnv::fnv(fnv::INIT, &display.screen), &display.palette);
            let _ = writeln!(out, "F {frame} {hash:016x}");
        }
        if matches!(output, Output::Sound | Output::Both) {
            let hash = pcm.iter().fold(fnv::INIT, |h, s| fnv::fnv(h, &s.to_le_bytes()));
            let _ = writeln!(out, "A {frame} {hash:016x}");
        }
    }
    Ok(())
}

/// A tic, with the fatal errors of what it, or an act before it, plays.
fn tic_with_sound(game: &mut Game) -> Result<(), Stop> {
    let result = game.ticker();
    game.sound.check()?;
    result
}
