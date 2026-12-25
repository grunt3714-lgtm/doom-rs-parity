//! Mode `math`: fixed point, tables, angles, distances and random numbers.

use crate::{case::Case, fixed, random::Random, tables, Failure};
use std::fmt::Write;

pub fn run(case: &Case) -> Result<String, Failure> {
    let mut out = String::new();
    for line in &case.lines {
        let bad = || Failure::Bad(format!("bad line: {line}"));
        let mut words = line.split_whitespace();
        let word = words.next().unwrap_or("");
        let n: Vec<i32> = words
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map_err(|_| bad())?;
        let at = |i: i32, len: usize| usize::try_from(i).map(|i| i % len).map_err(|_| bad());
        let value = match (word, n.as_slice()) {
            ("mul", &[a, b]) => i64::from(fixed::mul(a, b)),
            ("div", &[a, b]) => i64::from(fixed::div(a, b)),
            ("sin", &[a]) => i64::from(tables::FINESINE[at(a, tables::FINESINE.len())?]),
            ("tan", &[a]) => i64::from(tables::FINETANGENT[at(a, tables::FINETANGENT.len())?]),
            ("atan", &[a]) => i64::from(tables::TANTOANGLE[at(a, tables::TANTOANGLE.len())?]),
            ("angle", &[a, b, c, d]) => i64::from(tables::point_to_angle2(a, b, c, d)),
            ("dist", &[a, b]) => i64::from(fixed::approx_distance(a, b)),
            ("random", &[count]) => {
                let mut r = Random::default();
                for _ in 0..count {
                    let _ = write!(out, "{} ", r.p_random());
                }
                i64::from(r.m_random())
            }
            _ => return Err(bad()),
        };
        let _ = writeln!(out, "{value}");
    }
    out.push_str("END ok\n");
    Ok(out)
}
