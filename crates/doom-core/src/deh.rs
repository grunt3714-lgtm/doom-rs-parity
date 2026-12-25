//! DEHACKED patches (`deh_*.c`): a text that changes the tables, the messages
//! and the cheats. Freedoom's game data contains one.
//!
//! Warnings are not printed: they go to stderr in the original and change
//! nothing. Text is kept as one `char` per byte of the patch.

use crate::{
    defs::Defs,
    info::{NUMMOBJTYPES, NUMSTATES, STATES},
    items::{NUMAMMO, NUMWEAPONS},
    sounds::NUMSFX,
    strings::BEX_STRINGS,
};
use std::collections::HashMap;

/// Settings of the "Misc" section (`deh_misc.c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Misc {
    pub initial_health: i32,
    pub initial_bullets: i32,
    pub max_health: i32,
    pub max_armor: i32,
    pub green_armor_class: i32,
    pub blue_armor_class: i32,
    pub max_soulsphere: i32,
    pub soulsphere_health: i32,
    pub megasphere_health: i32,
    pub god_mode_health: i32,
    pub idfa_armor: i32,
    pub idfa_armor_class: i32,
    pub idkfa_armor: i32,
    pub idkfa_armor_class: i32,
    pub bfg_cells_per_shot: i32,
    /// Monsters of one kind can hurt each other.
    pub species_infighting: bool,
}

impl Default for Misc {
    fn default() -> Misc {
        Misc {
            initial_health: 100,
            initial_bullets: 50,
            max_health: 200,
            max_armor: 200,
            green_armor_class: 1,
            blue_armor_class: 2,
            max_soulsphere: 200,
            soulsphere_health: 100,
            megasphere_health: 200,
            god_mode_health: 100,
            idfa_armor: 200,
            idfa_armor_class: 2,
            idkfa_armor: 200,
            idkfa_armor_class: 2,
            bfg_cells_per_shot: 40,
            species_infighting: false,
        }
    }
}

const MAX_CHEAT_LEN: usize = 25;

/// The fixed part of `cheatseq_t`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cheat {
    /// The keys to type.
    pub sequence: String,
    /// The length before the patch. A cheat with a parameter that a patch made
    /// shorter than this never works (`cht_CheckCheat`).
    pub sequence_len: usize,
    /// How many more keys follow as a parameter.
    pub parameter_chars: usize,
}

/// The cheats a patch can change, by their names in the "Cheat" section.
#[derive(Debug, Clone)]
pub struct Cheats {
    pub mus: Cheat,
    pub choppers: Cheat,
    pub god: Cheat,
    pub ammo: Cheat,
    pub ammonokey: Cheat,
    pub noclip: Cheat,
    pub commercial_noclip: Cheat,
    pub powerup: [Cheat; 7],
    pub clev: Cheat,
    pub mypos: Cheat,
    pub amap: Cheat,
}

impl Default for Cheats {
    fn default() -> Cheats {
        let c = |sequence: &str, parameter_chars| Cheat {
            sequence: sequence.into(),
            sequence_len: sequence.len(),
            parameter_chars,
        };
        Cheats {
            mus: c("idmus", 2),
            choppers: c("idchoppers", 0),
            god: c("iddqd", 0),
            ammo: c("idkfa", 0),
            ammonokey: c("idfa", 0),
            noclip: c("idspispopd", 0),
            commercial_noclip: c("idclip", 0),
            powerup: [
                c("idbeholdv", 0),
                c("idbeholds", 0),
                c("idbeholdi", 0),
                c("idbeholdr", 0),
                c("idbeholda", 0),
                c("idbeholdl", 0),
                c("idbehold", 0),
            ],
            clev: c("idclev", 2),
            mypos: c("idmypos", 0),
            amap: c("iddt", 0),
        }
    }
}

impl Cheats {
    fn by_name(&mut self, name: &str) -> Option<&mut Cheat> {
        Some(match name.to_ascii_lowercase().as_str() {
            "change music" => &mut self.mus,
            "chainsaw" => &mut self.choppers,
            "god mode" => &mut self.god,
            "ammo & keys" => &mut self.ammo,
            "ammo" => &mut self.ammonokey,
            "no clipping 1" => &mut self.noclip,
            "no clipping 2" => &mut self.commercial_noclip,
            "invincibility" => &mut self.powerup[0],
            "berserk" => &mut self.powerup[1],
            "invisibility" => &mut self.powerup[2],
            "radiation suit" => &mut self.powerup[3],
            "auto-map" => &mut self.powerup[4],
            "lite-amp goggles" => &mut self.powerup[5],
            "behold menu" => &mut self.powerup[6],
            "level warp" => &mut self.clev,
            "player position" => &mut self.mypos,
            "map cheat" => &mut self.amap,
            _ => return None,
        })
    }
}

/// Texts that a patch replaces, found by the original text (`deh_str.c`).
#[derive(Debug, Clone, Default)]
pub struct Strings(HashMap<String, String>);

impl Strings {
    /// `DEH_String`: what to show for `text`. Lump names go through it too.
    pub fn get<'a>(&'a self, text: &'a str) -> &'a str {
        self.0.get(text).map_or(text, String::as_str)
    }

    /// The replacement of a `printf` format, or `format` itself if the
    /// replacement takes other arguments (`FormatStringReplacement`).
    pub fn get_format<'a>(&'a self, format: &'a str) -> &'a str {
        let new = self.get(format);
        let mut old_args = format_args_of(format);
        let fits = format_args_of(new).all(|n| match old_args.next() {
            // A character can be shown as a number, a string as a pointer.
            Some(o) => o == n || (o, n) == ('c', 'd') || (o, n) == ('s', 'p'),
            None => false,
        });
        if fits {
            new
        } else {
            format
        }
    }

    /// `DEH_AddStringReplacement`
    pub fn replace(&mut self, from: &str, to: &str) {
        self.0.insert(from.into(), to.into());
    }
}

/// The kinds of argument a `printf` format takes, one letter for each kind
/// (`NextFormatArgument`).
fn format_args_of(format: &str) -> impl Iterator<Item = char> + '_ {
    let mut chars = format.chars();
    std::iter::from_fn(move || {
        loop {
            if chars.next()? == '%' {
                if !chars.as_str().starts_with('%') {
                    break;
                }
                chars.next();
            }
        }
        chars.find_map(|c| match c {
            'd' | 'i' | 'o' | 'u' | 'x' | 'X' => Some('d'),
            'e' | 'E' | 'f' | 'F' | 'g' | 'G' | 'a' | 'A' => Some('f'),
            'c' | 'C' => Some('c'),
            's' | 'S' => Some('s'),
            'p' | 'n' => Some(c),
            _ => None,
        })
    })
}

/// `isspace` in the C locale.
fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t'..='\r')
}

/// `strtol` with base 10, or with the base in the prefix (`%i`): the number,
/// cut to an `int`, and the text behind it.
fn number(text: &str, any_base: bool) -> Option<(i32, &str)> {
    let text = text.trim_start_matches(is_space);
    let (negative, digits) = match text.strip_prefix(['-', '+']) {
        Some(rest) => (text.starts_with('-'), rest),
        None => (false, text),
    };
    let hex = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
        .filter(|h| h.starts_with(|c: char| c.is_ascii_hexdigit()));
    let (base, digits) = match hex {
        Some(h) if any_base => (16, h),
        _ if any_base && digits.starts_with('0') => (8, digits),
        _ => (10, digits),
    };
    let end = digits
        .find(|c: char| !c.is_digit(base))
        .unwrap_or(digits.len());
    if end == 0 {
        return None;
    }
    let value = digits[..end]
        .chars()
        .filter_map(|c| c.to_digit(base))
        .fold(0i64, |v, d| {
            let v = v.saturating_mul(i64::from(base));
            let d = i64::from(d);
            if negative {
                v.saturating_sub(d)
            } else {
                v.saturating_add(d)
            }
        });
    Some((value as i32, &digits[end..]))
}

fn atoi(text: &str) -> i32 {
    number(text, false).map_or(0, |(n, _)| n)
}

/// `sscanf(line, "WORD %i")`: the number after `word`, whose case counts.
fn number_after(line: &str, word: &str) -> Option<i32> {
    number(line.strip_prefix(word)?, true).map(|(n, _)| n)
}

/// `sscanf(line, "Pointer %*i (%*s %i)")`: the second number.
fn pointer_frame(line: &str) -> Option<i32> {
    let (_, rest) = number(line.strip_prefix("Pointer")?, true)?;
    let rest = rest.trim_start_matches(is_space).strip_prefix('(')?;
    let rest = rest.trim_start_matches(is_space);
    number(&rest[rest.find(is_space)?..], true).map(|(n, _)| n)
}

/// `DEH_ParseAssignment`: the name and the value around the first '='.
fn assignment(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line.split_once('=')?;
    Some((name.trim_matches(is_space), value.trim_matches(is_space)))
}

/// An error that ends the reading (`DEH_Error`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub &'static str);

/// Reads characters and lines (`deh_io.c`).
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    /// The next character, with CR LF as one LF (`DEH_GetChar`).
    fn char(&mut self) -> Option<char> {
        let c = *self.data.get(self.pos)?;
        self.pos += 1;
        if c == b'\r' && self.data.get(self.pos) == Some(&b'\n') {
            self.pos += 1;
            return Some('\n');
        }
        Some(char::from(c))
    }

    /// The next line. `extended` allows "\n" in it, and a backslash at its end
    /// to go on in the next line, without the blanks there (`DEH_ReadLine`).
    fn line(&mut self, extended: bool) -> Option<String> {
        let mut line = String::new();
        let mut continued = false;
        loop {
            let mut c = self.char();
            if c.is_none() && line.is_empty() {
                return None;
            }
            if extended && c == Some('\\') {
                c = self.char();
                if c == Some('n') {
                    line.push('\n');
                    continue;
                }
                if c == Some('\n') {
                    continued = true;
                    continue;
                }
            }
            match c {
                None | Some('\n') => return Some(line),
                Some(c) if continued && is_space(c) => {}
                Some(c) => {
                    continued = false;
                    if c != '\0' {
                        line.push(c);
                    }
                }
            }
        }
    }

    /// `len` characters, up to the first zero.
    fn text(&mut self, len: usize) -> String {
        let text: String = (0..len).map_while(|_| self.char()).collect();
        match text.find('\0') {
            Some(end) => text[..end].into(),
            None => text,
        }
    }
}

/// The section being read, with the entry it changes. An entry that does not
/// exist is `None`: its lines are skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Ammo(Option<usize>),
    Cheat,
    Frame(Option<usize>),
    Misc,
    Pointer(Option<usize>),
    Sound(Option<usize>),
    Text,
    Thing(Option<usize>),
    Weapon(Option<usize>),
    Strings,
}

/// Changes `defs` as the patch says (`DEH_ParseContext`). Changes made before an
/// error stay.
pub fn apply(defs: &mut Defs, patch: &[u8]) -> Result<(), Error> {
    let mut reader = Reader {
        data: patch,
        pos: 0,
    };
    match reader.line(false).as_deref() {
        Some("Patch File for DeHackEd v2.3" | "Patch File for DeHackEd v3.0") => {}
        _ => return Err(Error("not a DEHACKED patch")),
    }
    let mut parser = Parser {
        defs,
        long_strings: false,
        long_cheats: false,
        extended_strings: false,
    };
    let mut section = None;
    while let Some(line) = reader.line(section == Some(Section::Strings)) {
        let line = line.trim_start_matches(is_space);
        if line.starts_with('#') {
            parser.comment(line);
        } else if line.is_empty() {
            section = None;
        } else if let Some(s) = section {
            parser.line(s, line)?;
        } else {
            section = parser.start(line, &mut reader)?;
        }
    }
    Ok(())
}

struct Parser<'a> {
    defs: &'a mut Defs,
    long_strings: bool,
    long_cheats: bool,
    extended_strings: bool,
}

impl Parser<'_> {
    /// Chocolate Doom's magic comments (`DEH_ParseComment`).
    fn comment(&mut self, line: &str) {
        self.long_strings |= line.contains("*allow-long-strings*");
        self.long_cheats |= line.contains("*allow-long-cheats*");
        self.extended_strings |= line.contains("*allow-extended-strings*");
    }

    /// The first line of a section. The section "Text" is read here to its end.
    fn start(&mut self, line: &str, reader: &mut Reader) -> Result<Option<Section>, Error> {
        let index = |n: Option<i32>, len: usize| {
            n.and_then(|n| usize::try_from(n).ok()).filter(|&n| n < len)
        };
        // The original reads 19 characters of the name.
        let word: String = line.chars().take_while(|&c| !is_space(c)).take(19).collect();
        Ok(Some(match word.to_ascii_lowercase().as_str() {
            "ammo" => Section::Ammo(index(number_after(line, "Ammo"), NUMAMMO)),
            "cheat" => Section::Cheat,
            "frame" => Section::Frame(index(number_after(line, "Frame"), NUMSTATES)),
            "misc" => Section::Misc,
            "pointer" => Section::Pointer(index(pointer_frame(line), NUMSTATES)),
            "sound" => Section::Sound(index(number_after(line, "Sound"), NUMSFX)),
            "text" => {
                self.text(line, reader)?;
                Section::Text
            }
            "thing" => {
                // Patches count from 1.
                let n = number_after(line, "Thing").map(|n| n.wrapping_sub(1));
                Section::Thing(index(n, NUMMOBJTYPES))
            }
            "weapon" => Section::Weapon(index(number_after(line, "Weapon"), NUMWEAPONS)),
            "[strings]" if self.extended_strings => Section::Strings,
            _ => return Ok(None),
        }))
    }

    /// `DEH_TextStart`: the lengths of two texts, then the texts.
    fn text(&mut self, line: &str, reader: &mut Reader) -> Result<(), Error> {
        let lengths = line
            .strip_prefix("Text")
            .and_then(|l| number(l, true))
            .and_then(|(from, l)| Some((from, number(l, true)?.0)));
        let Some((from, to)) = lengths else {
            return Ok(());
        };
        // A text in doom.exe has room up to the next multiple of 4 bytes.
        if !self.long_strings && to > (from | 3) {
            return Err(Error("the new text is longer than doom.exe allows"));
        }
        let (Ok(from), Ok(to)) = (usize::try_from(from), usize::try_from(to)) else {
            return Err(Error("a text with a negative length"));
        };
        let from = reader.text(from);
        let to = reader.text(to);
        self.defs.strings.replace(&from, &to);
        Ok(())
    }

    fn line(&mut self, section: Section, line: &str) -> Result<(), Error> {
        let Some((name, value)) = assignment(line) else {
            return Ok(());
        };
        let n = atoi(value);
        let key = name.to_ascii_lowercase();
        let key = key.as_str();
        match section {
            Section::Ammo(Some(i)) => match key {
                "per ammo" => self.defs.clipammo[i] = n,
                "max ammo" => self.defs.maxammo[i] = n,
                _ => {}
            },
            Section::Cheat => return self.cheat(name, value),
            Section::Frame(Some(i)) if i == NUMSTATES - 1 => return self.last_frame(key, n),
            Section::Frame(Some(i)) => self.frame(i, key, n),
            Section::Misc => self.misc(key, n),
            Section::Pointer(Some(i)) => {
                let from = usize::try_from(n).ok().and_then(|n| STATES.get(n));
                if let ("codep frame", Some(from)) = (key, from) {
                    self.defs.states[i].action = from.action;
                }
            }
            Section::Sound(Some(i)) => return self.sound(i, key, n),
            Section::Thing(Some(i)) => self.thing(i, key, n),
            Section::Weapon(Some(i)) => self.weapon(i, key, n),
            Section::Strings => {
                for (_, text) in BEX_STRINGS.iter().filter(|(n, _)| *n == name) {
                    self.defs.strings.replace(text, value);
                }
            }
            // No such entry, or text behind a "Text" section.
            _ => {}
        }
        Ok(())
    }

    fn cheat(&mut self, name: &str, value: &str) -> Result<(), Error> {
        let long = self.long_cheats;
        let Some(cheat) = self.defs.cheats.by_name(name) else {
            return Ok(());
        };
        let limit = MAX_CHEAT_LEN - cheat.parameter_chars;
        let keys = value.chars().take_while(|&c| c != '\u{ff}');
        // Without the magic comment, what does not fit in doom.exe is cut off.
        let room = if long { limit } else { cheat.sequence_len };
        cheat.sequence = keys.take(room).collect();
        if cheat.sequence.chars().count() >= limit {
            return Err(Error("the cheat is too long"));
        }
        Ok(())
    }

    fn frame(&mut self, i: usize, key: &str, n: i32) {
        let s = &mut self.defs.states[i];
        let field = match key {
            "sprite number" => &mut s.sprite,
            "sprite subnumber" => &mut s.frame,
            "duration" => &mut s.tics,
            "next frame" => &mut s.nextstate,
            "unknown 1" => &mut s.misc1,
            "unknown 2" => &mut s.misc2,
            _ => return,
        };
        *field = n;
    }

    /// The last state is outside the table in doom.exe, where `weaponinfo` is
    /// (`DEH_FrameOverflow`).
    fn last_frame(&mut self, key: &str, n: i32) -> Result<(), Error> {
        let w = &mut self.defs.weaponinfo[0];
        let field = match key {
            "duration" => &mut w.ammo,
            "codep frame" => &mut w.upstate,
            "next frame" => &mut w.downstate,
            "unknown 1" => &mut w.readystate,
            "unknown 2" => &mut w.atkstate,
            _ => return Err(Error("the last frame has no such field")),
        };
        *field = n;
        Ok(())
    }

    fn misc(&mut self, key: &str, n: i32) {
        let m = &mut self.defs.misc;
        let field = match key {
            "monsters infight" => {
                match n {
                    202 => m.species_infighting = false,
                    221 => m.species_infighting = true,
                    _ => {}
                }
                return;
            }
            "initial health" => &mut m.initial_health,
            "initial bullets" => &mut m.initial_bullets,
            "max health" => &mut m.max_health,
            "max armor" => &mut m.max_armor,
            "green armor class" => &mut m.green_armor_class,
            "blue armor class" => &mut m.blue_armor_class,
            "max soulsphere" => &mut m.max_soulsphere,
            "soulsphere health" => &mut m.soulsphere_health,
            "megasphere health" => &mut m.megasphere_health,
            "god mode health" => &mut m.god_mode_health,
            "idfa armor" => &mut m.idfa_armor,
            "idfa armor class" => &mut m.idfa_armor_class,
            "idkfa armor" => &mut m.idkfa_armor,
            "idkfa armor class" => &mut m.idkfa_armor_class,
            "bfg cells/shot" => &mut m.bfg_cells_per_shot,
            _ => return,
        };
        *field = n;
    }

    fn sound(&mut self, i: usize, key: &str, n: i32) -> Result<(), Error> {
        let s = &mut self.defs.sfx[i];
        match key {
            "value" => s.priority = n,
            // A pointer: 8 bytes here, and the original knows only up to 4.
            "zero 1" => return Err(Error("the link of a sound cannot be set")),
            "zero 2" => s.pitch = n,
            "zero 3" => s.volume = n,
            // "Neg. One 1" and "Neg. One 2" are set again when sound starts.
            _ => {}
        }
        Ok(())
    }

    fn thing(&mut self, i: usize, key: &str, n: i32) {
        let m = &mut self.defs.mobjinfo[i];
        let field = match key {
            "id #" => &mut m.doomednum,
            "initial frame" => &mut m.spawnstate,
            "hit points" => &mut m.spawnhealth,
            "first moving frame" => &mut m.seestate,
            "alert sound" => &mut m.seesound,
            "reaction time" => &mut m.reactiontime,
            "attack sound" => &mut m.attacksound,
            "injury frame" => &mut m.painstate,
            "pain chance" => &mut m.painchance,
            "pain sound" => &mut m.painsound,
            "close attack frame" => &mut m.meleestate,
            "far attack frame" => &mut m.missilestate,
            "death frame" => &mut m.deathstate,
            "exploding frame" => &mut m.xdeathstate,
            "death sound" => &mut m.deathsound,
            "speed" => &mut m.speed,
            "width" => &mut m.radius,
            "height" => &mut m.height,
            "mass" => &mut m.mass,
            "missile damage" => &mut m.damage,
            "action sound" => &mut m.activesound,
            "bits" => &mut m.flags,
            "respawn frame" => &mut m.raisestate,
            _ => return,
        };
        *field = n;
    }

    fn weapon(&mut self, i: usize, key: &str, n: i32) {
        let w = &mut self.defs.weaponinfo[i];
        let field = match key {
            "ammo type" => &mut w.ammo,
            "deselect frame" => &mut w.upstate,
            "select frame" => &mut w.downstate,
            "bobbing frame" => &mut w.readystate,
            "shooting frame" => &mut w.atkstate,
            "firing frame" => &mut w.flashstate,
            _ => return,
        };
        *field = n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{info::*, strings::*};

    fn patched(body: &str) -> (Defs, Result<(), Error>) {
        let mut d = Defs::default();
        let r = apply(&mut d, format!("Patch File for DeHackEd v3.0\r\n{body}").as_bytes());
        (d, r)
    }

    #[test]
    fn needs_a_signature() {
        assert!(apply(&mut Defs::default(), b"").is_err());
        assert!(apply(&mut Defs::default(), b"Patch File for DeHackEd v9\n").is_err());
    }

    #[test]
    fn sets_fields_of_every_table() {
        let (d, r) = patched(
            "Doom version = 19\n\nThing 2 (Trooper)\nhit POINTS = 21\nSpeed=0x10\nNo Such = 1\n\n\
             Frame 47\nDuration = 4\n\n# text\nWeapon 1\nAmmo type = 2 or 3\n\n\
             Ammo 3\nMax ammo = 9\nPer ammo = -2\n\nSound 0x2\r\nValue = 5\r\n\r\n\
             Pointer 1 (Frame 5)\nCodep Frame = 6\n\nMisc 0\nMax Health = 300\n\
             Monsters Infight = 221\n\nThing 999\nSpeed = 3\n\nframe 48\nDuration = 3\n",
        );
        assert_eq!(r, Ok(()));
        assert_eq!(d.mobjinfo[MT_POSSESSED].spawnhealth, 21);
        // Values are decimal, only the numbers of the entries can be hexadecimal.
        assert_eq!(d.mobjinfo[MT_POSSESSED].speed, 0);
        assert_eq!(d.states[47].tics, 4);
        assert_eq!(d.states[48], STATES[48], "\"frame\" is no \"Frame\"");
        assert_eq!(d.weaponinfo[1].ammo, 2);
        assert_eq!((d.maxammo[3], d.clipammo[3]), (9, -2));
        assert_eq!(d.sfx[2].priority, 5);
        assert_eq!(d.states[5].action, Some(Action::Punch));
        assert_eq!(d.misc.max_health, 300);
        assert!(d.misc.species_infighting);
        assert_eq!(d.mobjinfo[..1], MOBJINFO[..1]);
        assert_eq!(d.mobjinfo[2..], MOBJINFO[2..]);
    }

    #[test]
    fn the_last_frame_overflows_into_the_weapons() {
        let (d, r) = patched("Frame 966\nDuration = 1\nSprite number = 3\nUnknown 1 = 4\n");
        assert!(r.is_err());
        assert_eq!(d.weaponinfo[0].ammo, 1);
        assert_eq!(d.weaponinfo[0].readystate, S_PUNCH, "nothing after an error");
        assert_eq!(d.states, STATES);
    }

    #[test]
    fn replaces_texts() {
        let (d, r) = patched("Text 11 9\nMessages ONSounds on\n\nText 1 4\nabbbb");
        assert_eq!(d.strings.get(MSGON), "Sounds on");
        assert_eq!(d.strings.get(MSGOFF), MSGOFF);
        assert!(r.is_err());
        assert_eq!(patched("Text 1 3\nabbb").0.strings.get("a"), "bbb");
        let (d, _) = patched("# *allow-long-strings*\nText 1 4\nabbbb");
        assert_eq!(d.strings.get("a"), "bbbb");
    }

    #[test]
    fn strings_section_needs_the_magic_comment() {
        let body = "[STRINGS]\nGOTSUPER = one\\ntwo \\\n   three\n# x\nBGFLATE1 = F\n\nGOTCLIP = z\n";
        assert_eq!(patched(body).0.strings.get(GOTSUPER), GOTSUPER);
        let (d, _) = patched(&format!("# *allow-extended-strings*\n{body}"));
        assert_eq!(d.strings.get(GOTSUPER), "one\ntwo three");
        assert_eq!(d.strings.get("FLOOR4_8"), "F");
        assert_eq!(d.strings.get(GOTCLIP), GOTCLIP);
    }

    #[test]
    fn formats_keep_their_arguments() {
        let mut s = Strings::default();
        for (from, to, ok) in [
            ("a %s", "%s b", true),
            ("b %s", "no argument, 100%%", true),
            ("c %s", "%d", false),
            ("d %s", "%s %s", false),
            ("e %c", "%5i", true),
        ] {
            s.replace(from, to);
            assert_eq!(s.get_format(from), if ok { to } else { from });
        }
    }

    #[test]
    fn cheats_are_cut_to_the_old_length() {
        let (d, r) = patched("Cheat 0\nNo Clipping 1 = idclip\nGod mode = abcdefg\nChainsaw =\n");
        assert_eq!(r, Ok(()));
        assert_eq!(d.cheats.noclip.sequence, "idclip");
        assert_eq!(d.cheats.noclip.sequence_len, 10);
        assert_eq!(d.cheats.god.sequence, "abcde");
        assert_eq!(d.cheats.choppers.sequence, "");
        let long = "# *allow-long-cheats*\nCheat 0\nGod mode = ";
        let (d, r) = patched(&format!("{long}abcdefg\n"));
        assert_eq!((d.cheats.god.sequence.as_str(), r), ("abcdefg", Ok(())));
        assert!(patched(&format!("{long}{}\n", "x".repeat(25))).1.is_err());
    }

    #[test]
    fn numbers_as_in_c() {
        assert_eq!(number(" -12x", false), Some((-12, "x")));
        assert_eq!(number("0x1F)", true), Some((31, ")")));
        assert_eq!(number("010", true), Some((8, "")));
        assert_eq!(number("0x1F", false), Some((0, "x1F")));
        assert_eq!(number("", true), None);
        assert_eq!(atoi("4294967297"), 1);
        assert_eq!(atoi("99999999999999999999"), -1);
        assert_eq!(pointer_frame("Pointer 0 (Frame 12)"), Some(12));
        assert_eq!(pointer_frame("Pointer 0 Frame 12"), None);
    }
}
