//! DOOM in safe Rust, matching Chocolate Doom 3.1.0 frame for frame and
//! sample for sample. No I/O devices here: the core is given input events and
//! game data, and produces 320x200 indexed frames, a palette and 1260 stereo
//! samples per game tic. `docs/FORMAT.md` is the output contract.
#![forbid(unsafe_code)]

pub mod anims;
mod attack;
pub mod automap;
pub mod bosses;
pub mod case;
mod cast;
pub mod ceilings;
pub mod cheats;
pub mod defs;
pub mod deh;
mod donut;
pub mod display;
mod doors;
mod enemy;
mod finale;
pub mod fixed;
pub mod floors;
pub mod fnv;
pub mod frames;
pub mod game;
mod gfx;
pub mod info;
pub mod input;
mod inter;
pub mod intermission;
pub mod items;
pub mod level;
mod map;
mod lights;
mod math;
pub mod maputl;
pub mod menu;
pub mod messages;
pub mod midifile;
pub mod mixer;
pub mod mobj;
pub mod monsters;
pub mod movement;
mod mus;
pub mod mus2mid;
mod opl;
pub mod opl_driver;
pub mod opl3;
pub mod oplmusic;
pub mod plats;
pub mod pspr;
pub mod random;
pub mod render;
pub mod savefile;
pub mod savegame;
mod sight;
mod sim;
mod snd;
pub mod sound;
pub mod sounds;
pub mod spec;
pub mod sprites;
mod stats_screen;
pub mod status;
pub mod stop;
pub mod strings;
mod switches;
pub mod tables;
mod teleport;
pub mod textures;
pub mod thinker;
pub mod tick;
mod title;
mod user;
pub mod video;
mod view;
pub mod wad;
mod wipe;

use case::Case;

/// Why a case produced no result.
#[derive(Debug)]
pub enum Failure {
    /// This mode is not ported yet.
    NotImplemented(&'static str),
    /// The case reached something that is not ported yet.
    Unported(String),
    /// The case or the game data could not be read.
    Bad(String),
}

/// Loads game data by name ("doom1", "freedoom1", "freedoom2").
pub type LoadWad<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

/// Run one case in one mode and return the text that `refdoom` writes for it.
pub fn run(mode: &str, case: &Case, load: LoadWad) -> Result<String, Failure> {
    // Each port task fills in one or more arms.
    match mode {
        "math" => math::run(case),
        "wad" => wad::run(case, load),
        "tables" => defs::run(case, load),
        "gfx" => gfx::run(case, load),
        "map" => map::run(case, load),
        "view" => view::run(case, load),
        "mus" => mus::run(case),
        "opl" => opl::run(case),
        "snd" => snd::run(case, load),
        "sim" => frames::run(frames::Output::State, case, load),
        "video" => frames::run(frames::Output::Picture, case, load),
        "audio" => frames::run(frames::Output::Sound, case, load),
        "full" => frames::run(frames::Output::Both, case, load),
        other => Err(Failure::Bad(format!("unknown mode {other}"))),
    }
}
