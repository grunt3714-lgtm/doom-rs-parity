//! Floors that move and stairs that rise (`p_floor.c`), and the step that
//! everything makes that moves a floor or a ceiling.

use crate::{
    fixed::{Fixed, FRACUNIT},
    game::Game,
    level::{Sector, ML_TWOSIDED},
    sounds::{SFX_PSTOP, SFX_STNMOV},
    stop::Stop,
    thinker::{Thinker, ThinkerId},
    unported::SoundOrigin,
};

pub(crate) const FLOORSPEED: Fixed = FRACUNIT;

/// `STAIRS_UNINITIALIZED_CRUSH_FIELD_VALUE`: DOOM forgot to say whether stairs
/// crush. What was in memory hurts who does not fit, but as it is not 1 the
/// stairs do not go on.
const STAIRS_CRUSH: i32 = 10;

/// `result_e`: how a step went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Ok,
    /// Something is in the way.
    Crushed,
    /// The way is at its end.
    PastDest,
}

/// Which side of a sector moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plane {
    Floor,
    Ceiling,
}

/// `floor_e`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloorKind {
    /// To the highest floor around it. Stairs are of this kind, too.
    Lower,
    LowerToLowest,
    /// Fast, to 8 above the highest floor around it.
    TurboLower,
    /// To the lowest ceiling around it.
    Raise,
    /// To the next higher floor around it.
    RaiseToNearest,
    /// Takes the picture and the special of a sector around it at the end.
    LowerAndChange,
    Raise24,
    /// Takes the picture and the special of the front of the line at once.
    Raise24AndChange,
    /// By the height of the lowest texture around it.
    RaiseToTexture,
    RaiseCrush,
    RaiseTurbo,
    Raise512,
    /// The ring around a donut. It has a new picture when it is up.
    DonutRaise,
}

/// `stair_e`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StairKind {
    Build8,
    Turbo16,
}

/// `floormove_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Floor {
    pub kind: FloorKind,
    pub crush: i32,
    pub sector: usize,
    /// 1 up, -1 down.
    pub direction: i32,
    pub newspecial: i32,
    /// The new picture. It is a number of 16 bits, with two bytes behind it
    /// that are 0 (see `Game::turn_door`).
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}

impl Game {
    /// Starts a thinker that moves a sector.
    pub(crate) fn add_mover(&mut self, sector: usize, thinker: Thinker) -> ThinkerId {
        let id = self.thinkers.add(thinker);
        self.level.sectors[sector].specialdata = Some(id);
        id
    }

    /// `T_MovePlane`: one step up or down. If something does not fit, the
    /// plane goes back, unless it crushes.
    pub(crate) fn move_plane(
        &mut self,
        sector: usize,
        speed: Fixed,
        dest: Fixed,
        crush: i32,
        plane: Plane,
        direction: i32,
    ) -> Result<Step, Stop> {
        let now = &self.level.sectors[sector];
        let last = match plane {
            Plane::Floor => now.floorheight,
            Plane::Ceiling => now.ceilingheight,
        };
        let (next, past) = match direction {
            -1 => {
                let next = last.wrapping_sub(speed);
                (next, next < dest)
            }
            1 => {
                let next = last.wrapping_add(speed);
                (next, next > dest)
            }
            _ => return Ok(Step::Ok),
        };
        let stuck = self.set_height(sector, plane, if past { dest } else { next }, crush)? == 1;
        if past {
            if stuck {
                self.set_height(sector, plane, last, crush)?;
            }
            return Ok(Step::PastDest);
        }
        // Nothing stops a ceiling on its way up.
        if !stuck || (plane, direction) == (Plane::Ceiling, 1) {
            return Ok(Step::Ok);
        }
        // Only what makes a sector lower crushes.
        let crushes = crush == 1 && (plane, direction) != (Plane::Floor, -1);
        if !crushes {
            self.set_height(sector, plane, last, crush)?;
        }
        Ok(Step::Crushed)
    }

    /// Moves a plane and what it touches. The answer is that of
    /// `change_sector`.
    fn set_height(
        &mut self,
        sector: usize,
        plane: Plane,
        height: Fixed,
        crush: i32,
    ) -> Result<i32, Stop> {
        let s = &mut self.level.sectors[sector];
        match plane {
            Plane::Floor => s.floorheight = height,
            Plane::Ceiling => s.ceilingheight = height,
        }
        self.change_sector(sector, crush)
    }

    /// `T_MoveFloor`. Whether it is done.
    pub(crate) fn move_floor(&mut self, floor: &mut Floor) -> Result<bool, Stop> {
        let Floor {
            sector, direction, ..
        } = *floor;
        let step = self.move_plane(
            sector,
            floor.speed,
            floor.floordestheight,
            floor.crush,
            Plane::Floor,
            direction,
        )?;
        if self.leveltime & 7 == 0 {
            self.start_sound(SoundOrigin::Sector(sector), SFX_STNMOV);
        }
        if step != Step::PastDest {
            return Ok(false);
        }
        let s = &mut self.level.sectors[sector];
        s.specialdata = None;
        if matches!(
            (direction, floor.kind),
            (-1, FloorKind::LowerAndChange) | (1, FloorKind::DonutRaise)
        ) {
            s.special = floor.newspecial as i16;
            s.floorpic = floor.texture as i16;
        }
        self.start_sound(SoundOrigin::Sector(sector), SFX_PSTOP);
        Ok(true)
    }

    /// `EV_DoFloor`: whether any floor starts to move.
    pub(crate) fn do_floor(&mut self, line: usize, kind: FloorKind) -> Result<bool, Stop> {
        let tag = self.level.lines[line].tag;
        if kind != FloorKind::Raise24AndChange {
            return self.do_tagged_floor(tag, kind);
        }
        let mut starting = self.sectors_tagged(tag);
        starting.retain(|&s| self.level.sectors[s].specialdata.is_none());
        let any = self.do_tagged_floor(tag, kind)?;
        let front = &self.level.sectors[self.level.lines[line].frontsector];
        let (floorpic, special) = (front.floorpic, front.special);
        for sector in starting {
            let s = &mut self.level.sectors[sector];
            (s.floorpic, s.special) = (floorpic, special);
        }
        Ok(any)
    }

    /// `EV_DoFloor` without a line: the death of a boss moves floors.
    pub(crate) fn do_tagged_floor(&mut self, tag: i16, kind: FloorKind) -> Result<bool, Stop> {
        let mut any = false;
        for sector in self.sectors_tagged(tag) {
            if self.level.sectors[sector].specialdata.is_some() {
                continue;
            }
            any = true;
            let floor = self.new_floor(sector, kind)?;
            self.add_mover(sector, Thinker::Floor(floor));
        }
        Ok(any)
    }

    fn new_floor(&self, sector: usize, kind: FloorKind) -> Result<Floor, String> {
        let level = &self.level;
        let s = &level.sectors[sector];
        let mut floor = Floor {
            kind,
            crush: 0,
            sector,
            direction: 1,
            newspecial: 0,
            texture: 0,
            floordestheight: 0,
            speed: FLOORSPEED,
        };
        floor.floordestheight = match kind {
            FloorKind::Lower => {
                floor.direction = -1;
                level.highest_floor_surrounding(sector)
            }
            FloorKind::LowerToLowest => {
                floor.direction = -1;
                level.lowest_floor_surrounding(sector)
            }
            FloorKind::TurboLower => {
                floor.direction = -1;
                floor.speed = FLOORSPEED * 4;
                let highest = level.highest_floor_surrounding(sector);
                if highest == s.floorheight {
                    highest
                } else {
                    highest.wrapping_add(8 * FRACUNIT)
                }
            }
            FloorKind::Raise => level.lowest_ceiling_surrounding(sector).min(s.ceilingheight),
            FloorKind::RaiseCrush => {
                floor.crush = 1;
                let ceiling = level.lowest_ceiling_surrounding(sector).min(s.ceilingheight);
                ceiling.wrapping_sub(8 * FRACUNIT)
            }
            FloorKind::RaiseTurbo => {
                floor.speed = FLOORSPEED * 4;
                level.next_highest_floor(sector)?
            }
            FloorKind::RaiseToNearest => level.next_highest_floor(sector)?,
            FloorKind::Raise24 | FloorKind::Raise24AndChange => {
                s.floorheight.wrapping_add(24 * FRACUNIT)
            }
            FloorKind::RaiseToTexture => s.floorheight.wrapping_add(self.lowest_texture(sector)),
            FloorKind::Raise512 => s.floorheight.wrapping_add(512 * FRACUNIT),
            // A donut starts these itself.
            FloorKind::DonutRaise => s.floorheight,
            FloorKind::LowerAndChange => {
                floor.direction = -1;
                let dest = level.lowest_floor_surrounding(sector);
                let model = self.sector_to_become(sector, dest);
                let (pic, special) = model.map_or((s.floorpic, 0), |m| (m.floorpic, m.special));
                floor.texture = i32::from(pic as u16);
                floor.newspecial = special.into();
                dest
            }
        };
        Ok(floor)
    }

    /// The height of the lowest of the textures below the two-sided lines
    /// around `sector`. "No texture" counts as the first one there is.
    fn lowest_texture(&self, sector: usize) -> Fixed {
        let lines = self.level.sectors[sector].lines.iter().map(|&l| &self.level.lines[l]);
        lines
            .filter(|l| l.flags & ML_TWOSIDED != 0)
            .flat_map(|l| l.sidenum)
            .filter_map(|side| self.level.sides.get(usize::try_from(side).ok()?))
            .filter_map(|side| usize::try_from(side.bottomtexture).ok())
            .map(|texture| self.textures.get(texture).fixed_height())
            .min()
            .unwrap_or(Fixed::MAX)
    }

    /// The sector on the other side of the first line around `sector` that has
    /// its floor at `height`. The original counts the lines of the sector that
    /// it looked at last, so it can stop early, or go on with the lines of the
    /// sectors that follow in its list.
    fn sector_to_become(&self, sector: usize, height: Fixed) -> Option<&Sector> {
        let level = &self.level;
        let lines = level.sectors[sector..].iter().flat_map(|s| &s.lines);
        let mut count = level.sectors[sector].lines.len();
        for (i, &line) in lines.enumerate() {
            if i >= count {
                break;
            }
            let line = &level.lines[line];
            if line.flags & ML_TWOSIDED == 0 {
                continue;
            }
            let other = if line.frontsector == sector {
                line.backsector?
            } else {
                line.frontsector
            };
            let other = &level.sectors[other];
            if other.floorheight == height {
                return Some(other);
            }
            count = other.lines.len();
        }
        None
    }

    /// `EV_BuildStairs`: whether any stairs start to rise. Each step is the
    /// sector behind the one before, as long as the floors look the same.
    pub(crate) fn build_stairs(&mut self, line: usize, kind: StairKind) -> bool {
        let (speed, size) = match kind {
            StairKind::Build8 => (FLOORSPEED / 4, 8 * FRACUNIT),
            StairKind::Turbo16 => (FLOORSPEED * 4, 16 * FRACUNIT),
        };
        let tag = self.level.lines[line].tag;
        let mut any = false;
        let mut sector = 0;
        while sector < self.level.sectors.len() {
            let s = &self.level.sectors[sector];
            if s.tag != tag || s.specialdata.is_some() {
                sector += 1;
                continue;
            }
            any = true;
            let texture = s.floorpic;
            let mut height = s.floorheight.wrapping_add(size);
            loop {
                let floor = Floor {
                    kind: FloorKind::Lower,
                    crush: STAIRS_CRUSH,
                    sector,
                    direction: 1,
                    newspecial: 0,
                    texture: 0,
                    floordestheight: height,
                    speed,
                };
                self.add_mover(sector, Thinker::Floor(floor));
                match self.next_stair(sector, texture, size, &mut height) {
                    Some(next) => sector = next,
                    None => break,
                }
            }
            // The original forgets where it was, and looks for more stairs
            // after the last step.
            sector += 1;
        }
        any
    }

    /// The sector for the step after `sector`. Every one that looks right
    /// makes the step higher, even if it moves already and is passed over.
    fn next_stair(
        &self,
        sector: usize,
        texture: i16,
        size: Fixed,
        height: &mut Fixed,
    ) -> Option<usize> {
        for &line in &self.level.sectors[sector].lines {
            let line = &self.level.lines[line];
            if line.flags & ML_TWOSIDED == 0 || line.frontsector != sector {
                continue;
            }
            let next = line.backsector?;
            let s = &self.level.sectors[next];
            if s.floorpic != texture {
                continue;
            }
            *height = height.wrapping_add(size);
            if s.specialdata.is_none() {
                return Some(next);
            }
        }
        None
    }
}
