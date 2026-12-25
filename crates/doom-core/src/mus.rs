//! Mode `mus`: MUS songs converted to MIDI.

use crate::{case::Case, fnv, mus2mid::Converter, Failure};
use std::fmt::Write;

pub fn run(case: &Case) -> Result<String, Failure> {
    let mut converter = Converter::default();
    let mut out = String::new();
    // The reference passes over other lines, such as a "mus" without data.
    for (line, song) in case.lines.iter().filter_map(|l| Some((l, l.strip_prefix("mus ")?))) {
        let song = hex_bytes(song).ok_or_else(|| Failure::Bad(format!("bad mus directive: {line}")))?;
        let _ = match converter.convert(&song) {
            Some(midi) => writeln!(out, "ok {} {:016x}", midi.len(), fnv::fnv(fnv::INIT, &midi)),
            None => writeln!(out, "bad 0 {:016x}", 0),
        };
    }
    out.push_str("END ok\n");
    Ok(out)
}

/// Pairs of hex digits; like the reference, an odd last digit is left out.
fn hex_bytes(text: &str) -> Option<Vec<u8>> {
    let digit = |c: u8| char::from(c).to_digit(16).map(|d| d as u8);
    text.as_bytes()
        .chunks_exact(2)
        .map(|pair| Some(digit(pair[0])? << 4 | digit(pair[1])?))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The expected lines are what `refdoom mus` prints for the same case: a
    /// line without data, a song cut short whose velocity and delay show up in
    /// the next one (which also has a delay of more than 28 bits and an 8-bit
    /// controller value), and a controller number out of range.
    #[test]
    fn matches_the_reference() {
        let case = "mus\n\
            mus 4d55531a00000e000000000000009fbc05815f\n\
            mus 4d55531a00000e000000000000001f3ccf03ff8fffffff7fa090023b0e60\n\
            mus 4d55531a00000e00000000000000400b0060\n";
        assert_eq!(
            run(&Case::parse(case)).unwrap(),
            "bad 0 0000000000000000\n\
             ok 55 28b4ca42e2a3750e\n\
             bad 0 0000000000000000\n\
             END ok\n"
        );
    }

    #[test]
    fn refuses_bad_hex() {
        assert!(run(&Case::parse("mus 4d5x")).is_err());
    }
}
