//! Walls and floors that change by themselves (`P_InitPicAnims` and the first
//! part of `P_UpdateSpecials` in `p_spec.c`).

use crate::{
    defs::Defs,
    textures::{Flats, Textures},
    wad::Wad,
};

/// How many tics a picture stays (`animdef_t::speed`, the same for all).
const SPEED: i32 = 8;

/// The last and the first picture of each animation of flats (`animdefs`).
const FLATS: [(&str, &str); 9] = [
    ("NUKAGE3", "NUKAGE1"),
    ("FWATER4", "FWATER1"),
    ("SWATER4", "SWATER1"),
    ("LAVA4", "LAVA1"),
    ("BLOOD3", "BLOOD1"),
    // DOOM II
    ("RROCK08", "RROCK05"),
    ("SLIME04", "SLIME01"),
    ("SLIME08", "SLIME05"),
    ("SLIME12", "SLIME09"),
];

/// The same for wall textures.
const TEXTURES: [(&str, &str); 13] = [
    ("BLODGR4", "BLODGR1"),
    ("SLADRIP3", "SLADRIP1"),
    ("BLODRIP4", "BLODRIP1"),
    ("FIREWALL", "FIREWALA"),
    ("GSTFONT3", "GSTFONT1"),
    ("FIRELAVA", "FIRELAV3"),
    ("FIREMAG3", "FIREMAG1"),
    ("FIREBLU2", "FIREBLU1"),
    ("ROCKRED3", "ROCKRED1"),
    ("BFALL4", "BFALL1"),
    ("SFALL4", "SFALL1"),
    ("WFALL4", "WFALL1"),
    ("DBRAIN4", "DBRAIN1"),
];

/// `anim_t`: this many pictures from `first` on take turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Anim {
    first: i32,
    count: i32,
}

impl Anim {
    fn new(first: i32, last: i32, names: (&str, &str)) -> Result<Anim, String> {
        let count = last - first + 1;
        if count < 2 {
            let (end, start) = names;
            return Err(format!("P_InitPicAnims: bad cycle from {start} to {end}"));
        }
        Ok(Anim { first, count })
    }

    /// Sets what is shown for each of its pictures.
    fn show(self, leveltime: i32, translation: &mut [i32]) {
        for i in self.first..self.first + self.count {
            let shown = self.first + (leveltime / SPEED + i) % self.count;
            // A patched name can lead outside the flats.
            if let Some(t) = usize::try_from(i).ok().and_then(|i| translation.get_mut(i)) {
                *t = shown;
            }
        }
    }
}

/// The animations of this game data, and what is shown now.
#[derive(Debug, Clone)]
pub struct PicAnims {
    flat_anims: Vec<Anim>,
    texture_anims: Vec<Anim>,
    /// `flattranslation`: the flat to draw for each flat.
    pub flats: Vec<i32>,
    /// `texturetranslation`: the same for wall textures.
    pub textures: Vec<i32>,
}

impl PicAnims {
    /// `P_InitPicAnims`. An animation whose first picture the game data does
    /// not have is left out; a missing last picture is a fatal error.
    pub fn new(
        wad: &Wad,
        defs: &Defs,
        textures: &Textures,
        flats: Flats,
    ) -> Result<PicAnims, String> {
        let translated = |(end, start)| (defs.strings.get(end), defs.strings.get(start));
        let mut flat_anims = Vec::new();
        for names in FLATS.map(translated) {
            let (end, start) = names;
            if wad.check_num_for_name(start).is_some() {
                let last = flats.num_for_name(wad, end)?;
                flat_anims.push(Anim::new(flats.num_for_name(wad, start)?, last, names)?);
            }
        }
        let mut texture_anims = Vec::new();
        for names in TEXTURES.map(translated) {
            let (end, start) = names;
            if let Some(first) = textures.check_num_for_name(start.as_bytes()) {
                let last = textures.num_for_name(end.as_bytes())?;
                texture_anims.push(Anim::new(first as i32, last as i32, names)?);
            }
        }
        Ok(PicAnims {
            flat_anims,
            texture_anims,
            flats: (0..flats.count as i32).collect(),
            textures: (0..textures.len() as i32).collect(),
        })
    }

    /// Shows the pictures for this tic.
    pub(crate) fn update(&mut self, leveltime: i32) {
        for a in &self.flat_anims {
            a.show(leveltime, &mut self.flats);
        }
        for a in &self.texture_anims {
            a.show(leveltime, &mut self.textures);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_take_turns_every_eight_tics() {
        // The place in the cycle depends on the number of the picture, too.
        let anim = Anim { first: 4, count: 3 };
        let shown = |leveltime| {
            let mut t: Vec<i32> = (0..9).collect();
            anim.show(leveltime, &mut t);
            t
        };
        assert_eq!(shown(0), [0, 1, 2, 3, 5, 6, 4, 7, 8]);
        assert_eq!(shown(7), shown(0));
        assert_eq!(shown(8), [0, 1, 2, 3, 6, 4, 5, 7, 8]);
        assert_eq!(shown(24), shown(0));
    }

    #[test]
    fn a_cycle_needs_two_pictures() {
        assert!(Anim::new(3, 3, ("B", "A")).is_err());
        assert_eq!(Anim::new(3, 4, ("B", "A")), Ok(Anim { first: 3, count: 2 }));
    }
}
