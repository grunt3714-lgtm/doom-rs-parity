//! Mode `opl`: register writes and samples of the OPL3 emulator.

use crate::{case::Case, fnv, opl3::Chip, Failure};
use std::fmt::Write;

const SAMPLE_RATE: u32 = 44100;
/// The reference generates into a buffer of this many stereo samples.
const MAX_SAMPLES: usize = 4096;

pub fn run(case: &Case) -> Result<String, Failure> {
    let mut chip = Chip::new(SAMPLE_RATE);
    let mut text = String::new();
    for line in &case.lines {
        let bad = || Failure::Bad(format!("bad opl directive: {line}"));
        let words: Vec<&str> = line.split_whitespace().collect();
        match words[..] {
            ["w", reg, value] => {
                let reg = u32::from_str_radix(reg, 16).map_err(|_| bad())?;
                let value = u32::from_str_radix(value, 16).map_err(|_| bad())?;
                chip.write_reg_buffered(reg as u16, value as u8);
            }
            ["gen", n] => {
                let n: usize = n.parse().map_err(|_| bad())?;
                if n > MAX_SAMPLES {
                    return Err(bad());
                }
                let mut pcm = vec![0i16; n * 2];
                chip.generate_stream(&mut pcm);
                let hash = pcm.iter().fold(fnv::INIT, |h, s| fnv::fnv(h, &s.to_le_bytes()));
                let _ = writeln!(text, "A {hash:016x}");
            }
            _ => return Err(bad()),
        }
    }
    text.push_str("END ok\n");
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The expected hashes are what `refdoom opl` prints for the same case.

    #[test]
    fn four_operators_rhythm_and_vibrato() {
        let case = "w 105 1\nw 104 1\nw 20 21\nw 23 e1\nw 28 21\nw 2b 21\nw 40 10\nw 43 0\n\
            w 48 8\nw 4b 0\nw 60 f4\nw 63 f3\nw 68 f2\nw 6b f5\nw 80 24\nw 83 13\nw 88 35\n\
            w 8b 26\nw e3 5\nw eb 7\nw c0 3b\nw c3 31\nw a0 98\nw b0 31\nw bd ff\nw a7 40\n\
            w b7 0a\nw 51 0\nw 71 f8\nw 91 77\ngen 1\ngen 4000\nw b0 11\nw bd 20\ngen 4000\n";
        assert_eq!(
            run(&Case::parse(case)).unwrap(),
            "A 4d25767f9dce13f5\nA 8605806ae13d4ccf\nA bd9e7d93ff412051\nEND ok\n"
        );
    }

    /// More writes than the queue holds: the oldest are applied early.
    #[test]
    fn write_queue_overflow() {
        let mut case = String::new();
        for i in 0..1500 {
            let _ = writeln!(case, "w {:x} {:x}", 0x20 + i * 7 % 0xd6, i * 37 % 256);
        }
        case.push_str("gen 4000\n");
        assert_eq!(run(&Case::parse(&case)).unwrap(), "A dc2ea3556117d7f0\nEND ok\n");
    }

    #[test]
    fn refuses_what_the_reference_cannot_generate() {
        assert!(run(&Case::parse("gen 4097")).is_err());
        assert!(run(&Case::parse("play 1")).is_err());
    }
}
