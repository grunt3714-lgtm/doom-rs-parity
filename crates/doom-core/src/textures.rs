//! Wall textures, flats and light tables (`r_data.c`).
//!
//! The original builds a texture's composite columns when they are first drawn
//! and may drop them again. The result is always the same, so here they are
//! built once at the start.

use crate::{
    fixed::FRACBITS,
    video::{Column, Patch},
    wad::{Lump, Wad},
};
use std::collections::HashMap;

/// A patch in a texture (`texpatch_t`).
#[derive(Debug, Clone, Copy)]
struct TexPatch {
    x: i32,
    y: i32,
    lump: usize,
}

/// Where the pixels of a texture column are (`texturecolumnlump`,
/// `texturecolumnofs`; the offsets have 16 bits).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Source {
    /// No patch, or only lump 0: both read the composite.
    #[default]
    Nothing,
    Lump(usize),
    Composite,
}

/// `texture_t` and the arrays beside it.
#[derive(Debug)]
pub struct Texture {
    /// Padded with zeros.
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    width_mask: i32,
    columns: Vec<(Source, u16)>,
    composite: Vec<u8>,
}

/// All wall textures (`R_InitTextures`).
#[derive(Debug)]
pub struct Textures {
    list: Vec<Texture>,
    by_name: HashMap<[u8; 8], usize>,
}

/// A name as the hash table compares it: 8 characters, in any case.
fn key(name: &[u8]) -> [u8; 8] {
    let mut out = [0; 8];
    for (o, b) in out.iter_mut().zip(name.iter().take_while(|&&b| b != 0)) {
        *o = b.to_ascii_uppercase();
    }
    out
}

fn short(l: Lump, at: usize) -> Result<i32, String> {
    let b = l.get(at..at + 2).ok_or("a texture lump is too short")?;
    Ok(i16::from_le_bytes([b[0], b[1]]).into())
}

fn long(l: Lump, at: usize) -> Result<i32, String> {
    let b = l.get(at..at + 4).ok_or("a texture lump is too short")?;
    Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn count(l: Lump) -> Result<usize, String> {
    usize::try_from(long(l, 0)?).map_err(|_| "negative count in a texture lump".into())
}

impl Textures {
    pub fn new(wad: &Wad) -> Result<Textures, String> {
        let names = wad.lump_by_name("PNAMES")?;
        let patches: Vec<Option<usize>> = names
            .get(4..)
            .unwrap_or_default()
            .chunks_exact(8)
            .take(count(names)?)
            .map(|n| wad.check_num_for_name(std::str::from_utf8(&key(n)).ok()?))
            .collect();

        let mut list = Vec::new();
        for (lump, required) in [("TEXTURE1", true), ("TEXTURE2", false)] {
            if !required && wad.check_num_for_name(lump).is_none() {
                continue;
            }
            let l = wad.lump_by_name(lump)?;
            for i in 0..count(l)? {
                let offset = usize::try_from(long(l, 4 + 4 * i)?)
                    .ok()
                    .filter(|&o| o <= l.len())
                    .ok_or("R_InitTextures: bad texture directory")?;
                list.push(Texture::new(wad, l, offset, &patches)?);
            }
        }
        // The first texture of a name wins, unlike lumps.
        let mut by_name = HashMap::new();
        for (i, t) in list.iter().enumerate() {
            by_name.entry(key(&t.name)).or_insert(i);
        }
        Ok(Textures { list, by_name })
    }

    /// `numtextures`
    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn get(&self, texture: usize) -> &Texture {
        &self.list[texture]
    }

    /// `R_CheckTextureNumForName`. A name that starts with `-` means no
    /// texture, which is number 0.
    pub fn check_num_for_name(&self, name: &[u8]) -> Option<usize> {
        if name.first() == Some(&b'-') {
            return Some(0);
        }
        self.by_name.get(&key(name)).copied()
    }

    /// `R_TextureNumForName`: a missing texture is a fatal error.
    pub fn num_for_name(&self, name: &[u8]) -> Result<usize, String> {
        self.check_num_for_name(name).ok_or_else(|| {
            let name = String::from_utf8_lossy(name);
            format!("R_TextureNumForName: {name} not found")
        })
    }

    /// `R_GetColumn`: the pixels of a column; `col` wraps around.
    pub fn column<'a>(
        &'a self,
        wad: &'a Wad,
        texture: usize,
        col: i32,
    ) -> Result<Column<'a>, String> {
        let t = &self.list[texture];
        let (source, offset) = t.columns[(col & t.width_mask) as usize];
        let data = match source {
            Source::Lump(n) => wad.lump(n)?.bytes(),
            Source::Nothing | Source::Composite => &t.composite,
        };
        Ok(Column::new(data, offset as isize))
    }
}

impl Texture {
    /// Reads the definition at `at` in a texture lump (`maptexture_t`).
    fn new(wad: &Wad, l: Lump, at: usize, patches: &[Option<usize>]) -> Result<Texture, String> {
        let mut name = [0; 8];
        name.copy_from_slice(l.get(at..at + 8).ok_or("a texture lump is too short")?);
        let (width, height) = (short(l, at + 12)?, short(l, at + 14)?);
        if width <= 0 || height < 0 {
            return Err("a texture has no size".into());
        }
        let used = (0..short(l, at + 20)?.max(0) as usize)
            .map(|i| {
                let p = at + 22 + 10 * i;
                let lump = usize::try_from(short(l, p + 4)?)
                    .ok()
                    .and_then(|n| patches.get(n).copied().flatten())
                    .ok_or("R_InitTextures: Missing patch in texture")?;
                Ok(TexPatch {
                    x: short(l, p)?,
                    y: short(l, p + 2)?,
                    lump,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let mut t = Texture {
            name,
            width,
            height,
            // The largest power of two that is not wider.
            width_mask: (1 << width.ilog2()) - 1,
            columns: vec![Default::default(); width as usize],
            composite: Vec::new(),
        };
        t.generate_lookup(wad, &used)?;
        t.generate_composite(wad, &used)?;
        Ok(t)
    }

    /// `textureheight`
    pub fn fixed_height(&self) -> i32 {
        self.height << FRACBITS
    }

    /// `texturewidthmask`: columns wrap at this power of two, less one.
    pub fn width_mask(&self) -> i32 {
        self.width_mask
    }

    /// The columns of the texture that a patch covers.
    fn covered(&self, p: &TexPatch, patch: Patch) -> std::ops::Range<i32> {
        p.x.max(0)..(p.x + patch.width()).min(self.width)
    }

    /// `R_GenerateLookup`: columns with one patch are read from its lump, the
    /// others get a place in the composite.
    fn generate_lookup(&mut self, wad: &Wad, used: &[TexPatch]) -> Result<(), String> {
        // The original counts in bytes.
        let mut patch_count = vec![0u8; self.columns.len()];
        for p in used {
            let patch = Patch::new(wad.lump(p.lump)?);
            for x in self.covered(p, patch) {
                let i = x as usize;
                patch_count[i] = patch_count[i].wrapping_add(1);
                let source = match p.lump {
                    0 => Source::Nothing,
                    n => Source::Lump(n),
                };
                let offset = patch.column_offset((x - p.x) as usize);
                self.columns[i] = (source, offset.wrapping_add(3) as u16);
            }
        }
        let mut size = 0;
        for (column, &n) in self.columns.iter_mut().zip(&patch_count) {
            if n == 0 {
                // "Column without a patch": the original gives up here and
                // leaves the columns to the right as they are.
                break;
            }
            if n > 1 {
                *column = (Source::Composite, size as u16);
                if size > 0x10000 - self.height {
                    return Err("R_GenerateLookup: texture is >64k".into());
                }
                size += self.height;
            }
        }
        self.composite = vec![0; size as usize];
        Ok(())
    }

    /// `R_GenerateComposite`: later patches cover earlier ones.
    fn generate_composite(&mut self, wad: &Wad, used: &[TexPatch]) -> Result<(), String> {
        for p in used {
            let patch = Patch::new(wad.lump(p.lump)?);
            for x in self.covered(p, patch) {
                let (source, offset) = self.columns[x as usize];
                if source == Source::Composite {
                    let start = usize::from(offset);
                    let cache = &mut self.composite[start..start + self.height as usize];
                    draw_column_in_cache(patch.column((x - p.x) as usize), cache, p.y);
                }
            }
        }
        Ok(())
    }
}

/// `R_DrawColumnInCache`. A post cut off at the top keeps its first pixels,
/// not its last: the original's mistake.
fn draw_column_in_cache(column: Column, cache: &mut [u8], origin_y: i32) {
    for post in column.posts() {
        let top = origin_y + post.top;
        let end = (top + post.length).min(cache.len() as i32);
        for (i, y) in (top.max(0)..end).enumerate() {
            cache[y as usize] = post.pixels.at(i as isize);
        }
    }
}

/// Floor and ceiling pictures (`R_InitFlats`): the lumps between two markers.
#[derive(Debug, Clone, Copy)]
pub struct Flats {
    /// `firstflat`
    pub first: usize,
    /// `numflats`
    pub count: usize,
}

impl Flats {
    pub fn new(wad: &Wad) -> Result<Flats, String> {
        let first = wad.get_num_for_name("F_START")? + 1;
        let end = wad.get_num_for_name("F_END")?;
        Ok(Flats {
            first,
            count: end.saturating_sub(first),
        })
    }

    /// `R_FlatNumForName`. Any lump is accepted, so the number can lie outside
    /// the flats; it is relative to the first.
    pub fn num_for_name(self, wad: &Wad, name: &str) -> Result<i32, String> {
        let lump = wad
            .check_num_for_name(name)
            .ok_or_else(|| format!("R_FlatNumForName: {name} not found"))?;
        Ok(lump as i32 - self.first as i32)
    }
}

/// The light tables, 256 bytes each (`R_InitColormaps`).
pub fn colormaps(wad: &Wad) -> Result<Lump<'_>, String> {
    wad.lump_by_name("COLORMAP")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{video::tests::picture, wad::tests::build};

    /// A texture lump; a patch is (x, y, number in PNAMES).
    type Definition<'a> = (&'a [u8; 8], i16, i16, &'a [(i16, i16, i16)]);

    fn texture_lump(textures: &[Definition]) -> Vec<u8> {
        let mut out = (textures.len() as i32).to_le_bytes().to_vec();
        let mut body = Vec::new();
        for (name, width, height, patches) in textures {
            out.extend(((4 + 4 * textures.len() + body.len()) as i32).to_le_bytes());
            body.extend(*name);
            body.extend([0; 4]);
            body.extend(width.to_le_bytes());
            body.extend(height.to_le_bytes());
            body.extend([0; 4]);
            body.extend((patches.len() as i16).to_le_bytes());
            for (x, y, n) in *patches {
                for v in [*x, *y, *n, 0, 0] {
                    body.extend(v.to_le_bytes());
                }
            }
        }
        out.extend(body);
        out
    }

    fn wad(textures: &[Definition]) -> Wad {
        let a = picture((2, 3), (0, 0), &[&[(0, &[1, 2, 3])], &[(0, &[4, 5, 6])]]);
        let b = picture((1, 2), (0, 0), &[&[(0, &[8, 9])]]);
        let mut names = 3i32.to_le_bytes().to_vec();
        names.extend(b"pa\0\0\0\0\0\0PB\0\0\0\0\0\0GONE\0\0\0\0");
        let t = texture_lump(textures);
        let lumps: [(&[u8], &[u8]); 7] = [
            (b"F_START", b""),
            (b"PA", &a),
            (b"PB", &b),
            (b"F_END", b""),
            (b"PNAMES", &names),
            (b"TEXTURE1", &t),
            (b"TEXTURE2", &t),
        ];
        Wad::new(build(b"IWAD", &lumps)).unwrap()
    }

    fn pixels(t: &Textures, w: &Wad, n: usize, col: i32) -> [u8; 4] {
        let c = t.column(w, n, col).unwrap();
        [0, 1, 2, 3].map(|i| c.at(i))
    }

    #[test]
    fn single_patches_come_from_the_lump_and_overlaps_from_a_composite() {
        // PB covers column 1, one row above the texture.
        let w = wad(&[(b"WALL\0\0\0\0", 2, 3, &[(0, 0, 0), (1, -1, 1)])]);
        let t = Textures::new(&w).unwrap();
        assert_eq!((t.len(), t.get(0).width_mask()), (2, 1));
        // The byte after the pixels is the post's padding, then its end mark.
        assert_eq!(pixels(&t, &w, 0, 0), [1, 2, 3, 0]);
        // Row 0 shows the first pixel of the cut post, not the second.
        assert_eq!(pixels(&t, &w, 0, -1), [8, 5, 6, 0]);
        assert_eq!(t.column(&w, 0, 0).unwrap().at(-2), 3);
    }

    #[test]
    fn columns_right_of_a_gap_keep_the_last_patch() {
        let patches = [(0, 0, 0), (0, 0, 1), (3, 0, 0), (3, 0, 1)];
        let w = wad(&[(b"GAP\0\0\0\0\0", 4, 3, &patches)]);
        let t = Textures::new(&w).unwrap();
        assert_eq!(pixels(&t, &w, 0, 0), [8, 9, 3, 0]);
        assert_eq!(pixels(&t, &w, 0, 1), [4, 5, 6, 0]);
        // No patch: reads the start of the composite.
        assert_eq!(pixels(&t, &w, 0, 2), [8, 9, 3, 0]);
        // Two patches, but the original stopped before this column.
        assert_eq!(pixels(&t, &w, 0, 3), [8, 9, 0, 0xff]);
    }

    #[test]
    fn the_first_texture_of_a_name_wins() {
        let w = wad(&[(b"ONE\0\0\0\0\0", 1, 1, &[(0, 0, 0)]), (b"LONGNAME", 1, 1, &[(0, 0, 0)])]);
        let t = Textures::new(&w).unwrap();
        assert_eq!(t.len(), 4);
        assert_eq!(t.check_num_for_name(b"one"), Some(0));
        assert_eq!(t.check_num_for_name(b"longname2"), Some(1));
        assert_eq!(t.check_num_for_name(b"-"), Some(0));
        assert!(t.num_for_name(b"TWO").is_err());
    }

    #[test]
    fn a_missing_patch_is_fatal() {
        assert!(Textures::new(&wad(&[(b"BAD\0\0\0\0\0", 1, 1, &[(0, 0, 2)])])).is_err());
    }

    #[test]
    fn flats_are_numbered_from_the_marker() {
        let w = wad(&[]);
        let f = Flats::new(&w).unwrap();
        assert_eq!((f.first, f.count), (1, 2));
        assert_eq!(f.num_for_name(&w, "pb"), Ok(1));
        assert_eq!(f.num_for_name(&w, "F_START"), Ok(-1));
        assert!(f.num_for_name(&w, "NOPE").is_err());
    }
}
