//! Sprite pictures and which of them shows a thing's frame from which side
//! (`R_InitSpriteLumps` in `r_data.c`, `R_InitSprites` in `r_things.c`).

use crate::{fixed::FRACBITS, video::Patch, wad::Wad};

/// `sprnames` in `info.c`. The DEHACKED lumps in the Freedoom files rename none.
#[rustfmt::skip]
pub const SPRITE_NAMES: [&str; 138] = [
    "TROO", "SHTG", "PUNG", "PISG", "PISF", "SHTF", "SHT2", "CHGG", "CHGF", "MISG",
    "MISF", "SAWG", "PLSG", "PLSF", "BFGG", "BFGF", "BLUD", "PUFF", "BAL1", "BAL2",
    "PLSS", "PLSE", "MISL", "BFS1", "BFE1", "BFE2", "TFOG", "IFOG", "PLAY", "POSS",
    "SPOS", "VILE", "FIRE", "FATB", "FBXP", "SKEL", "MANF", "FATT", "CPOS", "SARG",
    "HEAD", "BAL7", "BOSS", "BOS2", "SKUL", "SPID", "BSPI", "APLS", "APBX", "CYBR",
    "PAIN", "SSWV", "KEEN", "BBRN", "BOSF", "ARM1", "ARM2", "BAR1", "BEXP", "FCAN",
    "BON1", "BON2", "BKEY", "RKEY", "YKEY", "BSKU", "RSKU", "YSKU", "STIM", "MEDI",
    "SOUL", "PINV", "PSTR", "PINS", "MEGA", "SUIT", "PMAP", "PVIS", "CLIP", "AMMO",
    "ROCK", "BROK", "CELL", "CELP", "SHEL", "SBOX", "BPAK", "BFUG", "MGUN", "CSAW",
    "LAUN", "PLAS", "SHOT", "SGN2", "COLU", "SMT2", "GOR1", "POL2", "POL5", "POL4",
    "POL3", "POL1", "POL6", "GOR2", "GOR3", "GOR4", "GOR5", "SMIT", "COL1", "COL2",
    "COL3", "COL4", "CAND", "CBRA", "COL6", "TRE1", "TRE2", "ELEC", "CEYE", "FSKU",
    "COL5", "TBLU", "TGRN", "TRED", "SMBT", "SMGT", "SMRT", "HDB1", "HDB2", "HDB3",
    "HDB4", "HDB5", "HDB6", "POB1", "POB2", "BRS1", "TLMP", "TLP2",
];

/// The most frames a sprite can have.
const MAX_FRAMES: usize = 29;

/// The size and origin of a sprite picture, in fixed point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteLump {
    /// `spritewidth`
    pub width: i32,
    /// `spriteoffset`
    pub offset: i32,
    /// `spritetopoffset`
    pub top_offset: i32,
}

/// One frame of a sprite (`spriteframe_t`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteFrame {
    /// False: one picture for all sides.
    pub rotate: bool,
    /// The picture for each of 8 sides, counted from the first sprite lump.
    pub lump: [usize; 8],
    /// Whether to mirror it.
    pub flip: [bool; 8],
}

/// All sprites.
#[derive(Debug, Clone)]
pub struct Sprites {
    /// `firstspritelump`
    pub first_lump: usize,
    pub lumps: Vec<SpriteLump>,
    /// The frames of each sprite, in the order of the names; a sprite without
    /// pictures has none (`sprites`).
    pub frames: Vec<Vec<SpriteFrame>>,
}

/// A frame while its pictures are being collected (`sprtemp`).
#[derive(Debug, Clone, Copy, Default)]
struct Partial {
    rotate: Option<bool>,
    sides: [Option<(usize, bool)>; 8],
}

impl Sprites {
    pub fn new(wad: &Wad, names: &[&str]) -> Result<Sprites, String> {
        let first_lump = wad.get_num_for_name("S_START")? + 1;
        let end = wad.get_num_for_name("S_END")?;
        let lumps = (first_lump..end)
            .map(|n| {
                let p = Patch::new(wad.lump(n)?);
                Ok(SpriteLump {
                    width: p.width() << FRACBITS,
                    offset: p.left_offset() << FRACBITS,
                    top_offset: p.top_offset() << FRACBITS,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let lump_names = (first_lump..end)
            .map(|n| wad.lump_name(n))
            .collect::<Result<Vec<_>, _>>()?;
        let frames = names
            .iter()
            .map(|name| sprite_frames(name, &lump_names))
            .collect::<Result<_, _>>()?;
        Ok(Sprites {
            first_lump,
            lumps,
            frames,
        })
    }
}

/// The frames of one sprite (`R_InitSpriteDefs`). A lump is called after the
/// sprite, a frame letter and a side (0: all sides); a second letter and side
/// use the same picture mirrored.
fn sprite_frames(sprite: &str, lump_names: &[&[u8]]) -> Result<Vec<SpriteFrame>, String> {
    let mut frames = [Partial::default(); MAX_FRAMES];
    let mut count = 0;
    for (lump, name) in lump_names.iter().enumerate() {
        let ours = name.get(..4);
        if !ours.is_some_and(|n| n.eq_ignore_ascii_case(sprite.as_bytes())) {
            continue;
        }
        let at = |i: usize| name.get(i).copied().unwrap_or(0);
        count = count.max(install(&mut frames, lump, at(4), at(5), false)?);
        if at(6) != 0 {
            count = count.max(install(&mut frames, lump, at(6), at(7), true)?);
        }
    }
    let finish = |f: &Partial| {
        let rotate = f.rotate.ok_or("a frame has no pictures")?;
        let mut out = SpriteFrame {
            rotate,
            lump: [0; 8],
            flip: [false; 8],
        };
        for (i, side) in f.sides.iter().enumerate() {
            (out.lump[i], out.flip[i]) = side.ok_or("a frame is missing rotations")?;
        }
        Ok(out)
    };
    frames[..count]
        .iter()
        .map(finish)
        .collect::<Result<_, &str>>()
        .map_err(|e| format!("R_InitSprites: sprite {sprite}: {e}"))
}

/// `R_InstallSpriteLump`; returns how many frames the sprite has at least.
fn install(
    frames: &mut [Partial; MAX_FRAMES],
    lump: usize,
    frame: u8,
    side: u8,
    flip: bool,
) -> Result<usize, String> {
    let fail = |what| Err(format!("R_InitSprites: sprite lump {lump}: {what}"));
    let number = usize::from(frame.wrapping_sub(b'A'));
    let side = side.wrapping_sub(b'0');
    let (Some(f), 0..=8) = (frames.get_mut(number), side) else {
        return fail("bad frame characters");
    };
    match (f.rotate, side) {
        (Some(false), 0) => return fail("two pictures for all sides"),
        (Some(true), 0) | (Some(false), _) => return fail("pictures for one and for all sides"),
        (None, 0) => {
            *f = Partial {
                rotate: Some(false),
                sides: [Some((lump, flip)); 8],
            }
        }
        _ => {
            f.rotate = Some(true);
            let s = &mut f.sides[usize::from(side) - 1];
            if s.replace((lump, flip)).is_some() {
                return fail("two pictures for one side");
            }
        }
    }
    Ok(number + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{video::tests::picture, wad::tests::build};

    fn frames(lumps: &[&str]) -> Result<Vec<SpriteFrame>, String> {
        let names: Vec<&[u8]> = lumps.iter().map(|n| n.as_bytes()).collect();
        sprite_frames("TROO", &names)
    }

    #[test]
    fn sides_can_share_a_mirrored_picture() {
        let f = frames(&[
            "trooA1", "TROOA2A8", "TROOA3A7", "TROOA4A6", "TROOA5", "XXXXZ9", "TROOB0",
        ])
        .unwrap();
        assert_eq!(f.len(), 2);
        assert!(f[0].rotate && !f[1].rotate);
        assert_eq!(f[0].lump, [0, 1, 2, 3, 4, 3, 2, 1]);
        assert_eq!(f[0].flip.map(u8::from), [0, 0, 0, 0, 0, 1, 1, 1]);
        assert_eq!(f[1].lump, [6; 8]);
        assert!(frames(&[]).unwrap().is_empty());
    }

    #[test]
    fn inconsistent_pictures_are_fatal() {
        for bad in [
            &["TROOA0", "TROOA0"][..],
            &["TROOA0", "TROOA1"],
            &["TROOA1", "TROOA0"],
            &["TROOA1", "TROOA1"],
            &["TROOA1"],
            &["TROOB0"],
            &["TROOA9"],
            &["TROO^0"],
            &["TROO"],
        ] {
            assert!(frames(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn sizes_are_fixed_point() {
        let p = picture((1, 1), (-2, 3), &[&[]]);
        let lumps: [(&[u8], &[u8]); 3] = [(b"S_START", b""), (b"TROOA0", &p), (b"S_END", b"")];
        let w = Wad::new(build(b"IWAD", &lumps)).unwrap();
        let s = Sprites::new(&w, &SPRITE_NAMES).unwrap();
        let expected = SpriteLump {
            width: 1 << 16,
            offset: -2 << 16,
            top_offset: 3 << 16,
        };
        assert_eq!((s.first_lump, &s.lumps[..]), (1, &[expected][..]));
        assert_eq!((s.frames[0].len(), s.frames[1].len()), (1, 0));
    }
}
