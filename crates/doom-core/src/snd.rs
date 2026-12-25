//! Mode `snd`: sound effects and music without the game (`probe_snd` in
//! `ref/headless/main.c`).

use crate::{
    case::Case,
    defs::Defs,
    fnv,
    mixer::{Mixer, NUM_CHANNELS, SAMPLES_PER_TIC},
    oplmusic::Music,
    wad::Wad,
    Failure, LoadWad,
};
use std::fmt::Write;

/// The music volume that the game sets when it starts.
const START_VOLUME: u8 = 8 * 8;

pub fn run(case: &Case, load: LoadWad) -> Result<String, Failure> {
    let iwad = case
        .first("iwad")
        .ok_or_else(|| Failure::Bad("the case names no iwad".into()))?;
    let wad = load(iwad).and_then(Wad::new).map_err(Failure::Bad)?;
    let defs = Defs::for_wad(&wad).map_err(Failure::Bad)?;
    let mut mixer = Mixer::default();
    let genmidi = wad.lump_by_name("GENMIDI").map_err(Failure::Bad)?;
    let mut music = Music::new(&genmidi);
    music.set_volume(START_VOLUME);

    let mut out = String::new();
    for line in &case.lines {
        let words: Vec<&str> = line.split_whitespace().collect();
        let bad = || Failure::Bad(format!("bad snd directive: {line}"));
        let int = |s: &str| s.parse::<i32>().map_err(|_| bad());
        match words[..] {
            // The pitch changes nothing, see `mixer`.
            ["play", channel, vol, sep, _pitch, name] => {
                let (channel, vol, sep) = (int(channel)?, int(vol)?, int(sep)?);
                // Number 0 is "none", not an effect.
                let is_name = |n: &usize| defs.sfx[*n].name.eq_ignore_ascii_case(name);
                let Some(sfx) = (1..defs.sfx.len()).find(is_name) else {
                    out.push_str("play none\n");
                    continue;
                };
                let Ok(handle) = mixer.start(&wad, &defs, sfx, channel, vol, sep) else {
                    out.push_str("END error\n");
                    return Ok(out);
                };
                let _ = writeln!(out, "play {handle}");
            }
            ["params", channel, vol, sep] => {
                mixer.update_params(int(channel)?, int(vol)?, int(sep)?);
            }
            ["stop", channel] => mixer.stop(int(channel)?),
            ["song", name, looping] => {
                let looping = int(looping)?;
                if music.is_playing() {
                    music.stop_song();
                }
                let song = match wad.check_num_for_name(name) {
                    Some(n) => music.register_song(&wad.lump(n).map_err(Failure::Bad)?),
                    None => None,
                };
                let _ = writeln!(out, "song {name} {}", u8::from(song.is_some()));
                if let Some(song) = song {
                    music.play_song(song, looping != 0);
                }
            }
            ["musvol", volume] => {
                let volume = volume.parse().ok().filter(|v| *v <= 127).ok_or_else(bad)?;
                music.set_volume(volume);
            }
            ["pause"] => music.pause(),
            ["resume"] => music.resume(),
            ["mix", tics] => {
                for _ in 0..int(tics)? {
                    let mut pcm = [0; SAMPLES_PER_TIC * 2];
                    mixer.mix(&mut pcm);
                    music.mix(&mut pcm);
                    let hash = pcm.iter().fold(fnv::INIT, |h, s| fnv::fnv(h, &s.to_le_bytes()));
                    let _ = writeln!(out, "A {hash:016x}");
                }
                for c in 0..NUM_CHANNELS as i32 {
                    out.push(if mixer.is_playing(c) { '1' } else { '0' });
                }
                out.push('\n');
            }
            // The reference passes over other lines.
            _ => {}
        }
    }
    out.push_str("END ok\n");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The expected lines are what `refdoom snd` prints for the same case:
    /// channels, volumes and separations out of range, no such effect, a linked
    /// effect, and lines that are not directives.
    #[test]
    fn matches_the_reference() {
        let case = "iwad doom1\nplay 16 100 100 127 pistol\nplay -1 100 100 127 pistol\n\
            play 15 300 -7 127 PISTOL\nplay 2 -4 400 127 pistol\nmix 1\n\
            play 2 90 60 60 nosuch\nplay 2 90 60 60 none\nparams 15 60 999\nparams 77 1 1\n\
            play 4 127 254 200 chgun\nstop 99\nmix 2\nplay 4 0 0 127 barexp\nstop 15\n\
            mix 0\nmix -3\nstop 4\nmix 1\nfoo\nplay 1 2\n";
        assert_eq!(
            run(&Case::parse(case), &load).unwrap(),
            "play -1\nplay -1\nplay 15\nplay 2\nA 3a83af18ca3f802e\n0010000000000001\n\
             play none\nplay none\nplay 4\nA 50b7ea9d3d918779\nA 1b68ef59ae02aa20\n\
             0010100000000001\nplay 4\n0010100000000000\n0010100000000000\n\
             A 62830ecaee761ce5\n0010000000000000\nEND ok\n"
        );
    }

    /// The shareware data has no super shotgun.
    #[test]
    fn a_missing_lump_ends_the_game() {
        let case = Case::parse("iwad doom1\nplay 0 100 100 127 dshtgn\nmix 1\n");
        assert_eq!(run(&case, &load).unwrap(), "END error\n");
    }

    fn load(name: &str) -> Result<Vec<u8>, String> {
        let path = format!("{}/../../wads/{name}.wad", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&path).map_err(|e| format!("{path}: {e}"))
    }

    // The expected hashes are of what `refdoom snd` writes for the same case.

    #[test]
    fn mus_songs_volume_and_pause() {
        let case = "iwad doom1\nmix 1\nsong D_E1M1 1\nmix 40\npause\nmix 5\nmusvol 90\n\
            resume\nmix 30\nsong NOTHERE 0\nmix 2\nsong D_INTROA 0\nmix 60\n";
        let out = run(&Case::parse(case), &load).unwrap();
        assert_eq!(fnv::fnv(fnv::INIT, out.as_bytes()), 0xb6de_4fa7_8283_7606);
    }

    #[test]
    fn midi_song() {
        let case = "iwad freedoom2\nsong D_DM2TTL 1\nmusvol 127\nmix 80\npause\nmix 7\n\
            resume\nmix 200\n";
        let out = run(&Case::parse(case), &load).unwrap();
        assert_eq!(fnv::fnv(fnv::INIT, out.as_bytes()), 0x3866_4928_75c2_18b7);
    }

    #[test]
    fn refuses_bad_directives() {
        for line in ["musvol 128", "musvol -1", "mix x", "song D_E1M1 yes"] {
            let case = Case::parse(&format!("iwad doom1\n{line}\n"));
            assert!(matches!(run(&case, &load), Err(Failure::Bad(_))), "{line}");
        }
    }
}
