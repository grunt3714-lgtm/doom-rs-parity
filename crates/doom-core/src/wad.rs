//! Game data files: the directory and the lumps in it (`w_wad.c`), and mode
//! `wad`. The whole file is in memory, so lumps are borrowed, not cached.

use crate::{case::Case, fnv, Failure, LoadWad};
use std::{collections::HashMap, fmt::Write, ops::Deref};

/// A lump name as the directory stores it, padded with zeros.
type Name = [u8; 8];

#[derive(Debug, Clone, Copy)]
struct Entry {
    name: Name,
    position: i32,
    size: i32,
}

/// One game data file. The errors are the original's fatal errors
/// (`I_Error`); their text is not part of the contract.
#[derive(Debug)]
pub struct Wad {
    data: Vec<u8>,
    entries: Vec<Entry>,
    by_name: HashMap<Name, usize>,
}

/// The bytes of a lump; use it as a slice.
#[derive(Debug, Clone, Copy)]
pub struct Lump<'a>(&'a [u8]);

impl<'a> Lump<'a> {
    /// The bytes, for as long as the `Wad` lives.
    pub fn bytes(self) -> &'a [u8] {
        self.0
    }

    /// The byte at `offset`, or 0 before the start or past the end. For the
    /// places where the original reads outside a lump (`docs/FORMAT.md`).
    pub fn at(self, offset: isize) -> u8 {
        usize::try_from(offset)
            .ok()
            .and_then(|i| self.0.get(i))
            .copied()
            .unwrap_or(0)
    }
}

impl Deref for Lump<'_> {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.0
    }
}

/// The first 8 bytes of `name`, up to a zero, padded with zeros (`strncpy`).
fn pad(name: &[u8]) -> Name {
    let mut out = [0; 8];
    for (o, &b) in out.iter_mut().zip(name.iter().take_while(|&&b| b != 0)) {
        *o = b;
    }
    out
}

fn word(b: &[u8]) -> i32 {
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

impl Wad {
    /// Reads the directory (`W_AddFile`, `W_GenerateHashTable`).
    pub fn new(data: Vec<u8>) -> Result<Wad, String> {
        let header = data.get(..12).ok_or("the file has no WAD header")?;
        let pwad = match &header[..4] {
            b"IWAD" => false,
            b"PWAD" => true,
            _ => return Err("the file has no IWAD or PWAD id".into()),
        };
        let count = word(&header[4..]);
        if pwad && count > 4046 {
            return Err(format!("{count} lumps, the limit in a PWAD is 4046"));
        }
        let directory = usize::try_from(count)
            .ok()
            .zip(usize::try_from(word(&header[8..])).ok())
            .and_then(|(n, start)| data.get(start..start.checked_add(n.checked_mul(16)?)?))
            .ok_or("the directory is outside the file")?;
        let entries: Vec<Entry> = directory
            .chunks_exact(16)
            .map(|e| Entry {
                position: word(e),
                size: word(&e[4..]),
                name: pad(&e[8..]),
            })
            .collect();
        // A later lump replaces an earlier one of the same name.
        let by_name = entries
            .iter()
            .enumerate()
            .map(|(i, e)| (e.name.map(|b| b.to_ascii_uppercase()), i))
            .collect();
        Ok(Wad {
            data,
            entries,
            by_name,
        })
    }

    /// `W_NumLumps`
    pub fn num_lumps(&self) -> usize {
        self.entries.len()
    }

    /// The last lump called `name`, in any case; only the first 8 characters
    /// count (`W_CheckNumForName`).
    pub fn check_num_for_name(&self, name: &str) -> Option<usize> {
        let key = pad(name.as_bytes()).map(|b| b.to_ascii_uppercase());
        self.by_name.get(&key).copied()
    }

    /// Like `check_num_for_name`, but a missing lump is a fatal error
    /// (`W_GetNumForName`).
    pub fn get_num_for_name(&self, name: &str) -> Result<usize, String> {
        self.check_num_for_name(name)
            .ok_or_else(|| format!("lump {name} not found"))
    }

    fn entry(&self, lump: usize) -> Result<&Entry, String> {
        self.entries
            .get(lump)
            .ok_or_else(|| format!("lump {lump} >= {}", self.entries.len()))
    }

    /// The name in the directory, without padding.
    pub fn lump_name(&self, lump: usize) -> Result<&[u8], String> {
        let name = &self.entry(lump)?.name;
        let len = name.iter().position(|&b| b == 0).unwrap_or(name.len());
        Ok(&name[..len])
    }

    /// The size in the directory (`W_LumpLength`).
    pub fn lump_length(&self, lump: usize) -> Result<i32, String> {
        Ok(self.entry(lump)?.size)
    }

    /// `W_CacheLumpNum`
    pub fn lump(&self, lump: usize) -> Result<Lump<'_>, String> {
        let e = self.entry(lump)?;
        // An empty lump reads nothing, wherever it says it is.
        if e.size == 0 {
            return Ok(Lump(&[]));
        }
        usize::try_from(e.position)
            .ok()
            .zip(usize::try_from(e.size).ok())
            .and_then(|(start, size)| self.data.get(start..start.checked_add(size)?))
            .map(Lump)
            .ok_or_else(|| format!("lump {lump} is outside the file"))
    }

    /// `W_CacheLumpName`
    pub fn lump_by_name(&self, name: &str) -> Result<Lump<'_>, String> {
        self.lump(self.get_num_for_name(name)?)
    }
}

/// Mode `wad`: `probe_wad` in `ref/headless/main.c`.
pub(crate) fn run(case: &Case, load: LoadWad) -> Result<String, Failure> {
    let iwad = case
        .first("iwad")
        .ok_or_else(|| Failure::Bad("the case names no iwad".into()))?;
    let wad = load(iwad).and_then(Wad::new).map_err(Failure::Bad)?;
    let mut out = String::new();
    for line in &case.lines {
        probe(&wad, line, &mut out).map_err(|e| Failure::Bad(format!("{line}: {e}")))?;
    }
    out.push_str("END ok\n");
    Ok(out)
}

fn probe(wad: &Wad, line: &str, out: &mut String) -> Result<(), String> {
    let hash = |n| wad.lump(n).map(|l| fnv::fnv(fnv::INIT, &l));
    let mut words = line.split_whitespace();
    match (words.next(), words.next()) {
        (Some("lump"), Some(name)) => {
            let _ = match wad.check_num_for_name(name) {
                None => writeln!(out, "lump {name} none"),
                Some(n) => {
                    let (len, h) = (wad.lump_length(n)?, hash(n)?);
                    writeln!(out, "lump {name} {n} {len} {h:016x}")
                }
            };
        }
        (Some("index"), Some(n)) => {
            let n: usize = n.parse().map_err(|_| "not a lump number")?;
            let n = n.checked_rem(wad.num_lumps()).ok_or("no lumps")?;
            let name = String::from_utf8_lossy(wad.lump_name(n)?);
            let (len, h) = (wad.lump_length(n)?, hash(n)?);
            let _ = writeln!(out, "index {n} {name} {len} {h:016x}");
        }
        (Some("directory"), None) => {
            let h = wad.entries.iter().fold(fnv::INIT, |h, e| {
                fnv::fnv(fnv::fnv(h, &e.name), &e.size.to_le_bytes())
            });
            let _ = writeln!(out, "directory {} {h:016x}", wad.num_lumps());
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn build(id: &[u8; 4], lumps: &[(&[u8], &[u8])]) -> Vec<u8> {
        let (mut body, mut dir) = (Vec::<u8>::new(), Vec::<u8>::new());
        for (name, data) in lumps {
            dir.extend((12 + body.len() as i32).to_le_bytes());
            dir.extend((data.len() as i32).to_le_bytes());
            let mut n = name.to_vec();
            n.resize(8, 0);
            dir.extend(n);
            body.extend(*data);
        }
        let mut file = id.to_vec();
        file.extend((lumps.len() as i32).to_le_bytes());
        file.extend((12 + body.len() as i32).to_le_bytes());
        file.extend(body);
        file.extend(dir);
        file
    }

    #[test]
    fn last_lump_of_a_name_wins_in_any_case() {
        let lumps: [(&[u8], &[u8]); 3] =
            [(b"THINGS", b"a"), (b"things", b"bc"), (b"LONGNAME", b"")];
        let w = Wad::new(build(b"IWAD", &lumps)).unwrap();
        assert_eq!(w.num_lumps(), 3);
        assert_eq!(w.check_num_for_name("Things"), Some(1));
        assert_eq!(w.lump_by_name("THINGS").unwrap().bytes(), b"bc");
        assert_eq!(w.lump(0).unwrap().bytes(), b"a");
        assert_eq!(w.check_num_for_name("longname2"), Some(2));
        assert_eq!(w.check_num_for_name("THING"), None);
        assert!(w.get_num_for_name("NOTHERE").is_err());
        assert!(w.lump(3).is_err());
    }

    #[test]
    fn bytes_after_a_zero_in_a_name_are_dropped() {
        let w = Wad::new(build(b"IWAD", &[(b"AB\0junk", b"x")])).unwrap();
        assert_eq!(w.lump_name(0).unwrap(), b"AB");
        assert_eq!(w.entries[0].name, *b"AB\0\0\0\0\0\0");
        assert_eq!(w.check_num_for_name("ab"), Some(0));
    }

    #[test]
    fn reads_outside_a_lump_are_zero() {
        let w = Wad::new(build(b"IWAD", &[(b"A", b"xy"), (b"B", b"zz")])).unwrap();
        let l = w.lump(0).unwrap();
        assert_eq!([-1, 0, 1, 2, 127].map(|i| l.at(i)), [0, b'x', b'y', 0, 0]);
    }

    #[test]
    fn damaged_files_are_errors() {
        assert!(Wad::new(b"IWAD".to_vec()).is_err());
        assert!(Wad::new(build(b"JUNK", &[])).is_err());
        let mut file = build(b"PWAD", &[(b"A", b"xy")]);
        let size_field = file.len() - 12;
        file[size_field] = 99;
        assert!(Wad::new(file.clone()).unwrap().lump(0).is_err());
        file.pop();
        assert!(Wad::new(file).is_err());
    }
}
