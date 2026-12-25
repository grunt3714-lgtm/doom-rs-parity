//! The game you play: a window, a keyboard, a mouse and a sound card around
//! `doom-core`. Everything that happens in the game happens in the core, one
//! `Show::frame` for each 1/35 of a second. This program only brings it the
//! events and takes away the pictures and the samples.
//!
//! `--backend null` does the same without any device and as fast as it can;
//! `--trace` writes a hash of every picture and of its samples. That is how
//! the check `playable` sees that this is the same game.
#![deny(unsafe_code)]

mod clock;
mod files;
mod keys;
mod options;
#[allow(unsafe_code)]
mod sdl;
mod window;

use doom_core::{
    fnv,
    frames::{ending_line, Show},
    game::{Game, GameMode, GameState},
    input::Event,
    stop::Stop,
    wad::Wad,
};
use files::Files;
use options::{Backend, Options, HELP};
use sdl::Sdl;
use std::{env, fs, process::ExitCode};
use window::Window;

/// How long the last sound is heard after "quit" in the menu: `I_WaitVBL(105)`,
/// 1.5 seconds.
const QUIT_FRAMES: i32 = 53;

/// What the game is played on.
trait Device {
    /// Waits until it is time for the next frame.
    fn wait(&mut self) {}

    /// Brings what the player did to the game. False if the player closed the
    /// window.
    fn events(&mut self, _game: &mut dyn FnMut(Event), _wants_mouse: bool) -> bool {
        true
    }

    /// Shows a frame and plays its samples.
    fn show(&mut self, _show: &Show) -> Result<(), String> {
        Ok(())
    }
}

/// No window, no sound, no waiting.
struct Null;

impl Device for Null {}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match Options::parse(&args) {
        Ok(None) => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Ok(Some(options)) => run(&options),
        Err(message) => {
            eprintln!("doom-play: {message}\nTry doom-play --help.");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("doom-play: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(options: &Options) -> Result<(), String> {
    let path = &options.iwad;
    let data = fs::read(path).map_err(|e| {
        let what = "cannot read the game data";
        format!("{what} {}: {e}\nGive a file like doom1.wad with --iwad.", path.display())
    })?;
    let game_data = fnv::fnv(fnv::INIT, &data);
    let wad = Wad::new(data).map_err(|e| format!("{}: {e}", path.display()))?;
    let title = title(&wad);
    let bad_data = |stop| format!("{}: {}", path.display(), message(&stop));
    let mut show = Show::new(wad, true).map_err(bad_data)?;

    if options.backend == Backend::Null {
        return finish(play(&mut show, &mut Null, None, options), &show, options);
    }
    let sdl = Sdl::start(options.sound)?;
    let files = Files::open(options.data.as_deref(), game_data)?;
    files.load(&mut show.game);
    let mut window = Window::open(&sdl, &title, options)?;
    let end = play(&mut show, &mut window, Some(&files), options);
    // The desktop comes back before anything is said.
    drop(window);
    drop(sdl);
    files.save_settings(&show.game);
    finish(end, &show, options)
}

/// Why the game is over, and the frames that it had.
struct End {
    stop: Result<(), Stop>,
    trace: String,
}

fn play(
    show: &mut Show,
    device: &mut dyn Device,
    files: Option<&Files>,
    options: &Options,
) -> Result<End, String> {
    let mut trace = String::new();
    let args: Vec<&str> = options.game.iter().map(String::as_str).collect();
    if let Err(stop) = show.start(&args) {
        return Ok(End { stop: Err(stop), trace });
    }
    let mut frame = 0;
    let stop = loop {
        if options.tics == Some(frame) {
            break Ok(());
        }
        device.wait();
        // The game does not look at the keyboard while the screen melts.
        if !show.is_melting() {
            let wants_mouse = wants_mouse(&show.game);
            let input = &mut show.game.input;
            if !device.events(&mut |event| input.post(event), wants_mouse) {
                break Err(Stop::Quit);
            }
        }
        if let Err(stop) = show.frame() {
            if stop == Stop::Quit && !show.game.single_demo {
                for _ in 0..QUIT_FRAMES {
                    device.wait();
                    show.sound_only();
                    device.show(show)?;
                }
            }
            break Err(stop);
        }
        frame += 1;
        if options.trace.is_some() {
            show.trace(frame, &mut trace);
        }
        if let Some(files) = files {
            files.keep_saved(&mut show.game);
        }
        device.show(show)?;
    };
    Ok(End { stop, trace })
}

/// Writes the trace, and says why the game ended if the player did not end it.
fn finish(end: Result<End, String>, show: &Show, options: &Options) -> Result<(), String> {
    let End { stop, mut trace } = end?;
    let complaint = stop.as_ref().err().filter(|s| **s != Stop::Quit).map(message);
    let stop = stop.map_err(|stop| show.game.ending(stop));
    let failed = !matches!(stop, Ok(()) | Err(Stop::Quit));
    if let (Some(path), Ok(line)) = (&options.trace, ending_line(stop)) {
        trace.push_str(line);
        fs::write(path, trace).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    match complaint {
        Some(complaint) if failed => Err(complaint),
        Some(complaint) => {
            // As in the original, an error ends a demo like its last tic.
            eprintln!("doom-play: the demo stopped: {complaint}");
            Ok(())
        }
        None => Ok(()),
    }
}

fn message(stop: &Stop) -> String {
    match stop {
        Stop::Quit => "the game is over".into(),
        Stop::Fatal(message) => format!("the game stopped: {message}"),
        Stop::Unported(what) => format!("the game stopped: {what} is not ported yet"),
    }
}

/// `D_GrabMouseCallback`: only somebody who plays needs the mouse.
fn wants_mouse(game: &Game) -> bool {
    let playing = game.gamestate == GameState::Level && game.demo.is_none();
    playing && !game.menu.active && !game.paused
}

/// `gamedescription`
fn title(wad: &Wad) -> String {
    let freedoom = wad.check_num_for_name("FREEDOOM").is_some();
    let name = match (GameMode::of(wad), freedoom) {
        (GameMode::Commercial, true) => "Freedoom: Phase 2",
        (_, true) => "Freedoom: Phase 1",
        (GameMode::Commercial, false) => "DOOM 2",
        (GameMode::Retail, false) => "The Ultimate DOOM",
        (GameMode::Registered, false) => "DOOM Registered",
        (GameMode::Shareware, false) => "DOOM Shareware",
    };
    format!("{name} - doom-rs")
}
