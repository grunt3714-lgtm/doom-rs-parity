//! Mode `gfx`: pictures, textures and sprites (`probe_gfx` in
//! `ref/headless/main.c`).

use crate::{
    case::Case,
    fnv,
    sprites::{Sprites, SPRITE_NAMES},
    textures::Textures,
    video::{self, Patch},
    wad::Wad,
    Failure, LoadWad,
};
use std::fmt::Write;

pub fn run(case: &Case, load: LoadWad) -> Result<String, Failure> {
    let iwad = case
        .first("iwad")
        .ok_or_else(|| Failure::Bad("the case names no iwad".into()))?;
    let wad = load(iwad).and_then(Wad::new).map_err(Failure::Bad)?;
    let mut out = String::new();
    // From here on an error is one that stops the original, too.
    let end = match probe_all(&wad, case, &mut out) {
        Ok(()) => "END ok\n",
        Err(_) => "END error\n",
    };
    out.push_str(end);
    Ok(out)
}

fn probe_all(wad: &Wad, case: &Case, out: &mut String) -> Result<(), String> {
    let textures = Textures::new(wad)?;
    let sprites = Sprites::new(wad, &SPRITE_NAMES)?;
    for line in &case.lines {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((&word, rest)) = words.split_first() else {
            continue;
        };
        // The entry a number selects from a list.
        let pick = |len: usize| rest.first()?.parse::<usize>().ok()?.checked_rem(len);
        match word {
            "patch" => {
                if let [name, numbers @ ..] = rest {
                    let numbers: Vec<i32> = numbers.iter().flat_map(|n| n.parse()).collect();
                    if let [x, y, flip] = numbers[..] {
                        patch(wad, name, (x, y), flip != 0, out)?;
                    }
                }
            }
            "texture" => {
                if let Some(n) = pick(textures.len()) {
                    texture(wad, &textures, n, out)?;
                }
            }
            "sprite" => {
                if let Some(n) = pick(sprites.lumps.len()) {
                    let s = &sprites.lumps[n];
                    let _ = writeln!(out, "sprite {n} {} {} {}", s.width, s.offset, s.top_offset);
                }
            }
            "frames" => {
                if let Some(n) = pick(sprites.frames.len()) {
                    let frames = &sprites.frames[n];
                    let _ = write!(out, "frames {n} {}", frames.len());
                    for f in frames {
                        for side in 0..if f.rotate { 8 } else { 1 } {
                            let _ = write!(out, " {}:{}", f.lump[side], u8::from(f.flip[side]));
                        }
                    }
                    out.push('\n');
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn patch(
    wad: &Wad,
    name: &str,
    (x, y): (i32, i32),
    flip: bool,
    out: &mut String,
) -> Result<(), String> {
    let p = Patch::new(wad.lump_by_name(name)?);
    let mut screen = vec![0; video::WIDTH * video::HEIGHT];
    let drawn = if flip {
        video::draw_patch_flipped(&mut screen, x, y, p)
    } else {
        video::draw_patch(&mut screen, x, y, p)
    };
    let _ = match drawn {
        Ok(()) => writeln!(out, "patch {name} {:016x}", fnv::fnv(fnv::INIT, &screen)),
        // Fatal in the original; its probe looks first and reports it.
        Err(_) => writeln!(out, "patch {name} offscreen {} {}", p.width(), p.height()),
    };
    Ok(())
}

fn texture(wad: &Wad, textures: &Textures, n: usize, out: &mut String) -> Result<(), String> {
    let t = textures.get(n);
    let width = t.width_mask() + 1;
    let mut hash = fnv::INIT;
    for x in 0..width {
        let column = textures.column(wad, n, x)?;
        let pixels: Vec<u8> = (0..t.height as isize).map(|y| column.at(y)).collect();
        hash = fnv::fnv(hash, &pixels);
    }
    let _ = writeln!(out, "texture {n} {width} {} {hash:016x}", t.height);
    Ok(())
}
