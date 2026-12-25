//! The command line.

use std::path::PathBuf;

pub const HELP: &str = "\
doom-play --iwad FILE [options]

  --iwad FILE       the game data: doom1.wad, freedoom1.wad, freedoom2.wad...
  --warp [E] M      start in this level: episode and map, or the map of DOOM II
  --skill N         1 (easiest) to 5
  --nomonsters, --fast, --respawn
  --demo NAME       play a demo from the game data, such as demo1
  --fullscreen      no window; Alt+Enter changes it
  --no-sound        for a computer without a sound card
  --no-mouse        leave the mouse alone
  --data DIR        where saved games and settings are kept
                    (default: ~/.local/share/doom-rs)

For tests:
  --tics N          stop after N frames
  --trace FILE      write a hash of every picture and of its sound
  --backend null    no window, no sound, and as fast as possible

Keys: arrows move and turn, Shift runs, Alt or , . go sideways, Ctrl fires,
Space opens, 1 to 7 choose a weapon, Tab shows the map, Esc the menu, F1 help.
Mouse: turn and walk; the left button fires, the right one with the mouse goes
sideways, the middle one walks. A double click on either of these opens.
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Sdl,
    Null,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub iwad: PathBuf,
    pub backend: Backend,
    pub tics: Option<i32>,
    pub trace: Option<PathBuf>,
    pub data: Option<PathBuf>,
    pub fullscreen: bool,
    pub sound: bool,
    pub mouse: bool,
    /// The arguments for the game, as the original has them.
    pub game: Vec<String>,
}

impl Options {
    /// `None` if only help is wanted.
    pub fn parse(args: &[String]) -> Result<Option<Options>, String> {
        let mut iwad = None;
        let mut options = Options {
            iwad: PathBuf::new(),
            backend: Backend::Sdl,
            tics: None,
            trace: None,
            data: None,
            fullscreen: false,
            sound: true,
            mouse: true,
            game: Vec::new(),
        };
        let mut args = args.iter().map(String::as_str).peekable();
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
            match arg {
                "--help" | "-h" => return Ok(None),
                "--iwad" => iwad = Some(value()?.into()),
                "--backend" => {
                    options.backend = match value()? {
                        "sdl" => Backend::Sdl,
                        "null" => Backend::Null,
                        other => return Err(format!("there is no backend {other}")),
                    }
                }
                "--tics" => options.tics = Some(number(arg, value()?, 0, i32::MAX)?),
                "--trace" => options.trace = Some(value()?.into()),
                "--data" => options.data = Some(value()?.into()),
                "--fullscreen" => options.fullscreen = true,
                "--no-sound" => options.sound = false,
                "--no-mouse" => options.mouse = false,
                "--demo" => options.game.extend(["-playdemo".into(), value()?.into()]),
                "--skill" => {
                    let skill = number(arg, value()?, 1, 5)?;
                    options.game.extend(["-skill".into(), skill.to_string()]);
                }
                "--warp" => {
                    let first = number(arg, value()?, 1, 99)?;
                    options.game.extend(["-warp".into(), first.to_string()]);
                    if let Some(map) = args.next_if(|a| !a.starts_with('-')) {
                        options.game.push(number(arg, map, 1, 9)?.to_string());
                    }
                }
                "--nomonsters" | "--fast" | "--respawn" => options.game.push(arg[1..].into()),
                _ => return Err(format!("unknown option {arg}")),
            }
        }
        options.iwad = iwad.ok_or("which game data? Give --iwad FILE, such as wads/doom1.wad")?;
        Ok(Some(options))
    }
}

fn number(option: &str, text: &str, least: i32, most: i32) -> Result<i32, String> {
    let number = text.parse().ok().filter(|n| (least..=most).contains(n));
    number.ok_or_else(|| format!("{option} needs a number from {least} to {most}, not {text}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Option<Options>, String> {
        let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
        Options::parse(&args)
    }

    #[test]
    fn the_line_of_the_check() {
        let line = "--iwad w/doom1.wad --demo demo1 --tics 1400 --backend null --trace out";
        let options = parse(line).unwrap().unwrap();
        assert_eq!(options.iwad, PathBuf::from("w/doom1.wad"));
        assert_eq!((options.backend, options.tics), (Backend::Null, Some(1400)));
        assert_eq!(options.trace, Some("out".into()));
        assert_eq!(options.game, ["-playdemo", "demo1"]);
    }

    #[test]
    fn levels_have_one_number_or_two() {
        let game = |line: &str| parse(line).unwrap().unwrap().game;
        assert_eq!(game("--iwad a --warp 1 3 --skill 4"), ["-warp", "1", "3", "-skill", "4"]);
        assert_eq!(game("--warp 12 --fast --iwad a"), ["-warp", "12", "-fast"]);
    }

    #[test]
    fn mistakes_are_named() {
        for (line, word) in [
            ("", "--iwad"),
            ("--iwad", "value"),
            ("--iwad a --skill 6", "1 to 5"),
            ("--iwad a --warp x", "not x"),
            ("--iwad a --tics -1", "not -1"),
            ("--iwad a --backend gl", "gl"),
            ("--iwad a --turbo", "--turbo"),
        ] {
            let message = parse(line).unwrap_err();
            assert!(message.contains(word), "{line}: {message}");
        }
        assert_eq!(parse("--help"), Ok(None));
    }
}
