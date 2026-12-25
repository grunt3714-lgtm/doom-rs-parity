//! `doom-rs MODE CASEFILE OUTFILE`: the port's side of every parity check.
//! Same arguments and same output as `refdoom`.
#![forbid(unsafe_code)]

use doom_core::{case::Case, run, Failure};
use std::{env, fs, process::exit};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: doom-rs MODE CASE OUT");
        exit(2);
    }
    let text = fs::read_to_string(&args[2]).unwrap_or_else(|e| {
        eprintln!("doom-rs: {}: {e}", args[2]);
        exit(2)
    });
    let dir = env::var("WADS").unwrap_or_else(|_| "wads".into());
    let load = |name: &str| {
        let path = format!("{dir}/{name}.wad");
        fs::read(&path).map_err(|e| format!("{path}: {e}"))
    };
    match run(&args[1], &Case::parse(&text), &load) {
        Ok(out) => {
            if let Err(e) = fs::write(&args[3], out) {
                eprintln!("doom-rs: {}: {e}", args[3]);
                exit(2);
            }
        }
        Err(Failure::NotImplemented(m)) => {
            eprintln!("doom-rs: mode {m} is not implemented yet");
            exit(3);
        }
        Err(Failure::Unported(what)) => {
            eprintln!("doom-rs: {what} is not ported yet");
            exit(3);
        }
        Err(Failure::Bad(m)) => {
            eprintln!("doom-rs: {m}");
            exit(2);
        }
    }
}
