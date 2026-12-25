//! DOOM in safe Rust, matching Chocolate Doom 3.1.0 frame for frame and
//! sample for sample. No I/O devices here: the core is given input events and
//! game data, and produces 320x200 indexed frames, a palette and 1260 stereo
//! samples per game tic. `docs/FORMAT.md` is the output contract.
#![forbid(unsafe_code)]

pub mod case;
pub mod fixed;
pub mod fnv;
mod math;
mod opl;
pub mod opl3;
pub mod random;
pub mod tables;

use case::Case;

/// Why a case produced no result.
#[derive(Debug)]
pub enum Failure {
    /// This mode is not ported yet.
    NotImplemented(&'static str),
    /// The case or the game data could not be read.
    Bad(String),
}

/// Loads game data by name ("doom1", "freedoom1", "freedoom2").
pub type LoadWad<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

/// Run one case in one mode and return the text that `refdoom` writes for it.
pub fn run(mode: &str, case: &Case, _wad: LoadWad) -> Result<String, Failure> {
    // Each port task fills in one or more arms.
    match mode {
        "math" => math::run(case),
        "wad" => Err(Failure::NotImplemented("wad")),
        "tables" => Err(Failure::NotImplemented("tables")),
        "gfx" => Err(Failure::NotImplemented("gfx")),
        "map" => Err(Failure::NotImplemented("map")),
        "view" => Err(Failure::NotImplemented("view")),
        "mus" => Err(Failure::NotImplemented("mus")),
        "opl" => opl::run(case),
        "snd" => Err(Failure::NotImplemented("snd")),
        "sim" => Err(Failure::NotImplemented("sim")),
        "video" => Err(Failure::NotImplemented("video")),
        "audio" => Err(Failure::NotImplemented("audio")),
        "full" => Err(Failure::NotImplemented("full")),
        other => Err(Failure::Bad(format!("unknown mode {other}"))),
    }
}
