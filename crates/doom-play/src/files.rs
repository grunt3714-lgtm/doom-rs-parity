//! Saved games and settings, kept from one run to the next.

use doom_core::{
    game::Game,
    savegame::{Save, SAVEFILES},
};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

pub struct Files {
    settings: PathBuf,
    /// Each file of game data has its own saved games.
    saves: PathBuf,
    /// Stands for the file of game data.
    game_data: u64,
}

impl Files {
    pub fn open(dir: Option<&Path>, game_data: u64) -> Result<Files, String> {
        let dir = dir.map(Path::to_owned).or_else(default_dir).ok_or(
            "there is no home directory for saved games and settings. Give one with --data DIR",
        )?;
        let saves = dir.join(format!("saves-{game_data:016x}"));
        fs::create_dir_all(&saves)
            .map_err(|e| format!("cannot create {}: {e}. Try --data DIR", saves.display()))?;
        Ok(Files { settings: dir.join("settings.txt"), saves, game_data })
    }

    fn save_path(&self, slot: usize) -> PathBuf {
        self.saves.join(format!("save{slot}"))
    }

    /// Gives the game what there is. What cannot be used is left alone and
    /// named.
    pub fn load(&self, game: &mut Game) {
        match fs::read_to_string(&self.settings) {
            Ok(text) => {
                for line in text.lines() {
                    let value = line.split_once(' ').and_then(|(n, v)| Some((n, v.parse().ok()?)));
                    if !value.is_some_and(|(name, value)| game.set(name, value)) {
                        eprintln!("doom-play: {}: bad line: {line}", self.settings.display());
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => eprintln!("doom-play: cannot read {}: {e}", self.settings.display()),
        }
        for slot in 0..SAVEFILES {
            let path = self.save_path(slot);
            let save = match fs::read(&path) {
                Ok(bytes) => Save::from_bytes(&bytes, self.game_data),
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => Err(e.to_string()),
            };
            match save {
                Ok(save) => game.saves[slot] = Some(save),
                Err(e) => eprintln!("doom-play: cannot use {}: {e}", path.display()),
            }
        }
    }

    /// Writes the game that was just saved, if there is one.
    pub fn keep_saved(&self, game: &mut Game) {
        let Some(slot) = game.just_saved.take() else {
            return;
        };
        let Some(save) = &game.saves[slot] else {
            return;
        };
        let path = self.save_path(slot);
        if let Err(e) = write(&path, &save.to_bytes(self.game_data)) {
            eprintln!("doom-play: cannot write {}: {e}", path.display());
            // In place of "game saved."
            game.players[game.who].message = Some("the saved game could not be written!".into());
        }
    }

    pub fn save_settings(&self, game: &Game) {
        let text: String = game.settings().map(|(n, value)| format!("{n} {value}\n")).collect();
        if let Err(e) = write(&self.settings, text.as_bytes()) {
            eprintln!("doom-play: cannot write {}: {e}", self.settings.display());
        }
    }
}

/// The old file stays until the new one is complete.
fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let new = path.with_extension("new");
    fs::write(&new, bytes)?;
    fs::rename(&new, path)
}

fn default_dir() -> Option<PathBuf> {
    let dir = |name| env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let data = dir("XDG_DATA_HOME").or_else(|| Some(dir("HOME")?.join(".local/share")))?;
    Some(data.join("doom-rs"))
}
