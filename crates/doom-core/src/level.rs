//! A level as the game uses it (`r_defs.h`) and how it is read from the game
//! data (`p_setup.c`). Pointers of the original are indices here. Where the
//! original would follow a pointer outside its arrays, loading fails.

use crate::{
    fixed::{self, Fixed, FRACBITS, FRACUNIT},
    tables::Angle,
    textures::{Flats, Textures},
    thinker::ThinkerId,
    wad::Wad,
};

// Indices into bounding boxes (`m_bbox.h`).
pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

/// `ML_BLOCKING`, a flag of a line: nothing but missiles can pass.
pub const ML_BLOCKING: i16 = 1;
/// `ML_BLOCKMONSTERS`: only the player and missiles can pass.
pub const ML_BLOCKMONSTERS: i16 = 2;
/// `ML_TWOSIDED`: there is a sector on either side.
pub const ML_TWOSIDED: i16 = 4;
/// `ML_DONTPEGTOP`: the upper texture hangs from the ceiling.
pub const ML_DONTPEGTOP: i16 = 8;
/// `ML_DONTPEGBOTTOM`: the lower or middle texture stands on the floor.
pub const ML_DONTPEGBOTTOM: i16 = 16;
/// `ML_SECRET`: the automap shows it as a wall, and monsters leave it alone.
pub const ML_SECRET: i16 = 32;
/// `ML_SOUNDBLOCK`: a noise gets through one of these, not two.
pub const ML_SOUNDBLOCK: i16 = 64;
/// `ML_MAPPED`: the player has seen the line, so the automap shows it.
pub const ML_MAPPED: i16 = 256;

/// In a node's child: the rest is the number of a subsector.
pub const NF_SUBSECTOR: u16 = 0x8000;

/// Shift from a distance to the origin of the block map to a block.
pub const MAPBLOCKSHIFT: u32 = FRACBITS + 7;

/// No thing is wider, so those in reach are at most one block away.
pub(crate) const MAXRADIUS: Fixed = 32 * FRACUNIT;

/// Stands for the sector at address 0 (`GetSectorAtNullAddress`), which lies
/// behind a two-sided line without a second side. See `Level::sector`.
pub const NULL_SECTOR: usize = usize::MAX;

/// `vertex_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}

/// `sector_t`
#[derive(Debug, Clone, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i16,
    pub ceilingpic: i16,
    pub lightlevel: i16,
    pub special: i16,
    pub tag: i16,
    /// The blocks to look at when a height changes.
    pub blockbox: [i32; 4],
    /// Where its sounds come from.
    pub soundorg: (Fixed, Fixed),
    /// The first thing in it; `Mobj::snext` leads to the others.
    pub thinglist: Option<ThinkerId>,
    /// Who made the last noise that was heard here.
    pub soundtarget: Option<ThinkerId>,
    /// `Game::validcount` when a noise last came through, and one more than
    /// the lines that muffled it on its way.
    pub validcount: i32,
    pub soundtraversed: i32,
    /// The thinker that moves it.
    pub specialdata: Option<ThinkerId>,
    /// The lines around it, in the order of their numbers.
    pub lines: Vec<usize>,
}

/// `side_t`
#[derive(Debug, Clone, Copy)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i16,
    pub bottomtexture: i16,
    pub midtexture: i16,
    pub sector: usize,
}

/// `slopetype_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlopeType {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

/// `line_t`
#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    /// -1 is no side.
    pub sidenum: [i16; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: SlopeType,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    /// `Game::validcount` when the line was last looked at.
    pub validcount: i32,
}

/// `seg_t`
#[derive(Debug, Clone, Copy)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    /// Can be `NULL_SECTOR`.
    pub backsector: Option<usize>,
}

/// `subsector_t`
#[derive(Debug, Clone, Copy)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: i16,
    pub firstline: i16,
}

/// `node_t`
#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

/// `mapthing_t`: a thing as the game data places it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub kind: i16,
    pub options: i16,
}

/// The block map: which lines and things are in each 128x128 square.
#[derive(Debug, Clone, Default)]
pub struct BlockMap {
    /// `blockmaplump`: the header, `blockmap` from entry 4 on, and the lists
    /// of lines, found by their place in the whole.
    pub lump: Vec<i16>,
    pub orgx: Fixed,
    pub orgy: Fixed,
    pub width: i32,
    pub height: i32,
    /// `blocklinks`: the first thing in each block; `Mobj::bnext` leads to
    /// the others.
    pub links: Vec<Option<ThinkerId>>,
}

/// Everything `P_SetupLevel` reads but the things, which it spawns.
#[derive(Debug, Clone, Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub blockmap: BlockMap,
    /// `rejectmatrix`: a bit for each pair of sectors that never see each
    /// other.
    pub reject: Vec<u8>,
    null_sector: Sector,
}

/// A record of the game data: little-endian 16-bit numbers and names.
#[derive(Clone, Copy)]
struct Record<'a>(&'a [u8]);

impl<'a> Record<'a> {
    fn short(self, at: usize) -> i16 {
        i16::from_le_bytes([self.0[at], self.0[at + 1]])
    }

    /// A whole number as fixed point.
    fn fixed(self, at: usize) -> Fixed {
        Fixed::from(self.short(at)) << FRACBITS
    }

    fn name(self, at: usize) -> &'a [u8] {
        &self.0[at..at + 8]
    }
}

/// The records of `size` bytes in a lump. An incomplete one at the end is
/// left out.
fn records(
    wad: &Wad,
    lump: usize,
    size: usize,
) -> Result<impl Iterator<Item = Record<'_>>, String> {
    Ok(wad.lump(lump)?.bytes().chunks_exact(size).map(Record))
}

/// `index` if it is below `len`.
fn checked(index: i16, len: usize, what: &str) -> Result<usize, String> {
    usize::try_from(index)
        .ok()
        .filter(|&i| i < len)
        .ok_or_else(|| format!("there is no {what} {index}"))
}

impl Level {
    /// Reads the level whose name is lump `lump`.
    pub fn load(
        wad: &Wad,
        textures: &Textures,
        flats: Flats,
        lump: usize,
    ) -> Result<Level, String> {
        // The lumps that follow the name (`ML_THINGS` and so on).
        const LINEDEFS: usize = 2;
        const SIDEDEFS: usize = 3;
        const VERTEXES: usize = 4;
        const SEGS: usize = 5;
        const SSECTORS: usize = 6;
        const NODES: usize = 7;
        const SECTORS: usize = 8;
        const REJECT: usize = 9;
        const BLOCKMAP: usize = 10;

        let mut level = Level {
            blockmap: BlockMap::load(wad, lump + BLOCKMAP)?,
            // What DOS 6.22 has at address 0. The original starts with that
            // dump, though its help for `-setmem` names DOS 7.1 as the default.
            null_sector: Sector {
                floorheight: 0x0019_9257,
                ceilingheight: 0x0070_06f4,
                ..Sector::default()
            },
            ..Level::default()
        };
        level.vertexes = records(wad, lump + VERTEXES, 4)?
            .map(|r| Vertex {
                x: r.fixed(0),
                y: r.fixed(2),
            })
            .collect();
        level.load_sectors(wad, flats, lump + SECTORS)?;
        level.load_sides(wad, textures, lump + SIDEDEFS)?;
        level.load_lines(wad, lump + LINEDEFS)?;
        level.load_nodes(wad, lump + NODES)?;
        level.load_segs(wad, lump + SEGS)?;
        level.load_subsectors(wad, lump + SSECTORS)?;
        level.group_lines();
        level.load_reject(wad, lump + REJECT)?;
        Ok(level)
    }

    /// `P_LoadSectors`
    fn load_sectors(&mut self, wad: &Wad, flats: Flats, lump: usize) -> Result<(), String> {
        let flat = |name| {
            let name = String::from_utf8_lossy(name);
            flats.num_for_name(wad, &name).map(|n| n as i16)
        };
        for r in records(wad, lump, 26)? {
            self.sectors.push(Sector {
                floorheight: r.fixed(0),
                ceilingheight: r.fixed(2),
                floorpic: flat(r.name(4))?,
                ceilingpic: flat(r.name(12))?,
                lightlevel: r.short(20),
                special: r.short(22),
                tag: r.short(24),
                ..Sector::default()
            });
        }
        Ok(())
    }

    /// `P_LoadSideDefs`
    fn load_sides(&mut self, wad: &Wad, textures: &Textures, lump: usize) -> Result<(), String> {
        let texture = |name| textures.num_for_name(name).map(|n| n as i16);
        for r in records(wad, lump, 30)? {
            self.sides.push(Side {
                textureoffset: r.fixed(0),
                rowoffset: r.fixed(2),
                toptexture: texture(r.name(4))?,
                bottomtexture: texture(r.name(12))?,
                midtexture: texture(r.name(20))?,
                sector: checked(r.short(28), self.sectors.len(), "sector")?,
            });
        }
        Ok(())
    }

    /// `P_LoadLineDefs`
    fn load_lines(&mut self, wad: &Wad, lump: usize) -> Result<(), String> {
        for r in records(wad, lump, 14)? {
            let v1 = checked(r.short(0), self.vertexes.len(), "vertex")?;
            let v2 = checked(r.short(2), self.vertexes.len(), "vertex")?;
            let (a, b) = (self.vertexes[v1], self.vertexes[v2]);
            let (dx, dy) = (b.x.wrapping_sub(a.x), b.y.wrapping_sub(a.y));
            let slopetype = if dx == 0 {
                SlopeType::Vertical
            } else if dy == 0 {
                SlopeType::Horizontal
            } else if fixed::div(dy, dx) > 0 {
                SlopeType::Positive
            } else {
                SlopeType::Negative
            };
            let sidenum = [r.short(10), r.short(12)];
            let sector = |side| {
                let side = checked(side, self.sides.len(), "side")?;
                Ok::<_, String>(self.sides[side].sector)
            };
            self.lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: r.short(4),
                special: r.short(6),
                tag: r.short(8),
                sidenum,
                bbox: [a.y.max(b.y), a.y.min(b.y), a.x.min(b.x), a.x.max(b.x)],
                slopetype,
                // The original can load a line without a front, but
                // `P_GroupLines` then follows a null pointer.
                frontsector: sector(sidenum[0])?,
                backsector: match sidenum[1] {
                    -1 => None,
                    side => Some(sector(side)?),
                },
                validcount: 0,
            });
        }
        Ok(())
    }

    /// `P_LoadNodes`
    fn load_nodes(&mut self, wad: &Wad, lump: usize) -> Result<(), String> {
        self.nodes = records(wad, lump, 28)?
            .map(|r| Node {
                x: r.fixed(0),
                y: r.fixed(2),
                dx: r.fixed(4),
                dy: r.fixed(6),
                bbox: [8, 16].map(|at| [0, 2, 4, 6].map(|i| r.fixed(at + i))),
                children: [24, 26].map(|at| r.short(at) as u16),
            })
            .collect();
        Ok(())
    }

    /// `P_LoadSegs`
    fn load_segs(&mut self, wad: &Wad, lump: usize) -> Result<(), String> {
        for r in records(wad, lump, 12)? {
            let linedef = checked(r.short(6), self.lines.len(), "line")?;
            let side = checked(r.short(8), 2, "side of a line")?;
            let line = &self.lines[linedef];
            let sidedef = checked(line.sidenum[side], self.sides.len(), "side")?;
            let backsector = (line.flags & ML_TWOSIDED != 0).then(|| {
                // Without a side this is a "glass hack": a window that nothing
                // can pass.
                usize::try_from(line.sidenum[side ^ 1])
                    .ok()
                    .and_then(|s| self.sides.get(s))
                    .map_or(NULL_SECTOR, |s| s.sector)
            });
            self.segs.push(Seg {
                v1: checked(r.short(0), self.vertexes.len(), "vertex")?,
                v2: checked(r.short(2), self.vertexes.len(), "vertex")?,
                offset: r.fixed(10),
                angle: r.fixed(4) as Angle,
                sidedef,
                linedef,
                frontsector: self.sides[sidedef].sector,
                backsector,
            });
        }
        Ok(())
    }

    /// `P_LoadSubsectors`, and their sectors from `P_GroupLines`.
    fn load_subsectors(&mut self, wad: &Wad, lump: usize) -> Result<(), String> {
        for r in records(wad, lump, 4)? {
            let firstline = r.short(2);
            let seg = checked(firstline, self.segs.len(), "seg")?;
            self.subsectors.push(Subsector {
                sector: self.sides[self.segs[seg].sidedef].sector,
                numlines: r.short(0),
                firstline,
            });
        }
        Ok(())
    }

    /// `P_GroupLines`: the lines around each sector, its middle and its blocks.
    fn group_lines(&mut self) {
        for (i, line) in self.lines.iter().enumerate() {
            self.sectors[line.frontsector].lines.push(i);
            if let Some(back) = line.backsector.filter(|&b| b != line.frontsector) {
                self.sectors[back].lines.push(i);
            }
        }
        let map = &self.blockmap;
        for sector in &mut self.sectors {
            // `M_ClearBox`
            let mut bbox = [Fixed::MIN, Fixed::MAX, Fixed::MAX, Fixed::MIN];
            for &line in &sector.lines {
                let line = &self.lines[line];
                add_to_box(&mut bbox, self.vertexes[line.v1]);
                add_to_box(&mut bbox, self.vertexes[line.v2]);
            }
            let middle = |a: Fixed, b: Fixed| a.wrapping_add(b) / 2;
            sector.soundorg = (
                middle(bbox[BOXRIGHT], bbox[BOXLEFT]),
                middle(bbox[BOXTOP], bbox[BOXBOTTOM]),
            );
            let block = |at: Fixed, origin: Fixed, margin: Fixed| {
                at.wrapping_sub(origin).wrapping_add(margin) >> MAPBLOCKSHIFT
            };
            sector.blockbox = [
                block(bbox[BOXTOP], map.orgy, MAXRADIUS).min(map.height - 1),
                block(bbox[BOXBOTTOM], map.orgy, -MAXRADIUS).max(0),
                block(bbox[BOXLEFT], map.orgx, -MAXRADIUS).max(0),
                block(bbox[BOXRIGHT], map.orgx, MAXRADIUS).min(map.width - 1),
            ];
        }
    }

    /// `P_LoadReject`. A lump that is too short is filled up with what DOOM
    /// had in memory after it (`PadRejectArray`).
    fn load_reject(&mut self, wad: &Wad, lump: usize) -> Result<(), String> {
        self.reject = wad.lump(lump)?.to_vec();
        let needed = (self.sectors.len() * self.sectors.len()).div_ceil(8);
        if self.reject.len() < needed {
            // `totallines`
            let lines: usize = self.sectors.iter().map(|s| s.lines.len()).sum();
            let zone_block = [lines as u32 * 4 + 24, 0, 50, 0x001d_4a11];
            let padding = zone_block.iter().flat_map(|w| w.to_le_bytes());
            let missing = needed - self.reject.len();
            self.reject.extend(padding.take(missing));
            self.reject.resize(needed, 0);
        }
        Ok(())
    }

    /// The sector with this number, which can be `NULL_SECTOR`.
    pub fn sector(&self, sector: usize) -> &Sector {
        match sector {
            NULL_SECTOR => &self.null_sector,
            n => &self.sectors[n],
        }
    }

    /// `R_PointInSubsector`
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        let Some(root) = self.nodes.len().checked_sub(1) else {
            return 0;
        };
        let mut child = root as u16;
        while child & NF_SUBSECTOR == 0 {
            let node = &self.nodes[usize::from(child)];
            child = node.children[node.point_on_side(x, y)];
        }
        usize::from(child & !NF_SUBSECTOR)
    }

    /// `getNextSector`: the sector on the other side of a two-sided line.
    pub fn next_sector(&self, line: usize, sector: usize) -> Option<usize> {
        let line = &self.lines[line];
        if line.flags & ML_TWOSIDED == 0 {
            None
        } else if line.frontsector == sector {
            line.backsector
        } else {
            Some(line.frontsector)
        }
    }

    /// The sectors that `next_sector` finds around a sector.
    pub(crate) fn neighbours(&self, sector: usize) -> impl Iterator<Item = &Sector> {
        self.sectors[sector]
            .lines
            .iter()
            .filter_map(move |&l| self.next_sector(l, sector))
            .map(|s| &self.sectors[s])
    }

    /// `P_FindMinSurroundingLight`
    pub fn min_surrounding_light(&self, sector: usize, max: i32) -> i32 {
        self.neighbours(sector)
            .map(|s| s.lightlevel.into())
            .fold(max, i32::min)
    }

    /// `P_FindLowestCeilingSurrounding`
    pub fn lowest_ceiling_surrounding(&self, sector: usize) -> Fixed {
        self.neighbours(sector)
            .map(|s| s.ceilingheight)
            .fold(Fixed::MAX, Fixed::min)
    }

    /// `P_FindHighestCeilingSurrounding`: at least 0.
    pub fn highest_ceiling_surrounding(&self, sector: usize) -> Fixed {
        self.neighbours(sector)
            .map(|s| s.ceilingheight)
            .fold(0, Fixed::max)
    }

    /// `P_FindLowestFloorSurrounding`: at most the sector's own.
    pub fn lowest_floor_surrounding(&self, sector: usize) -> Fixed {
        self.neighbours(sector)
            .map(|s| s.floorheight)
            .fold(self.sectors[sector].floorheight, Fixed::min)
    }

    /// `P_FindHighestFloorSurrounding`: at least -500.
    pub fn highest_floor_surrounding(&self, sector: usize) -> Fixed {
        self.neighbours(sector)
            .map(|s| s.floorheight)
            .fold(-500 * FRACUNIT, Fixed::max)
    }

    /// `P_FindNextHighestFloor`: the lowest floor around a sector that is
    /// higher than its own, which is the answer if there is none. The original
    /// has room for so many floors, and one more changes what it looks for.
    pub fn next_highest_floor(&self, sector: usize) -> Result<Fixed, String> {
        const MAX_ADJOINING_SECTORS: usize = 20;
        let own = self.sectors[sector].floorheight;
        let mut height = own;
        let mut higher = Vec::new();
        for floor in self.neighbours(sector).map(|s| s.floorheight) {
            if floor > height {
                match higher.len() {
                    n if n == MAX_ADJOINING_SECTORS + 1 => height = floor,
                    n if n == MAX_ADJOINING_SECTORS + 2 => {
                        return Err("Sector with more than 22 adjoining sectors".into());
                    }
                    _ => {}
                }
                higher.push(floor);
            }
        }
        Ok(higher.into_iter().min().unwrap_or(own))
    }
}

/// `M_AddToBox`. The first point sets only one edge in each direction.
fn add_to_box(bbox: &mut [Fixed; 4], v: Vertex) {
    if v.x < bbox[BOXLEFT] {
        bbox[BOXLEFT] = v.x;
    } else if v.x > bbox[BOXRIGHT] {
        bbox[BOXRIGHT] = v.x;
    }
    if v.y < bbox[BOXBOTTOM] {
        bbox[BOXBOTTOM] = v.y;
    } else if v.y > bbox[BOXTOP] {
        bbox[BOXTOP] = v.y;
    }
}

impl Node {
    /// `R_PointOnSide`: 0 is the front.
    pub fn point_on_side(&self, x: Fixed, y: Fixed) -> usize {
        let back = if self.dx == 0 {
            if x <= self.x {
                self.dy > 0
            } else {
                self.dy < 0
            }
        } else if self.dy == 0 {
            if y <= self.y {
                self.dx < 0
            } else {
                self.dx > 0
            }
        } else {
            let (dx, dy) = (x.wrapping_sub(self.x), y.wrapping_sub(self.y));
            if (self.dy ^ self.dx ^ dx ^ dy) < 0 {
                // The signs are enough.
                (self.dy ^ dx) < 0
            } else {
                let left = fixed::mul(self.dy >> FRACBITS, dx);
                let right = fixed::mul(dy, self.dx >> FRACBITS);
                right >= left
            }
        };
        usize::from(back)
    }
}

impl BlockMap {
    /// `P_LoadBlockMap`
    fn load(wad: &Wad, lump: usize) -> Result<BlockMap, String> {
        let lump: Vec<i16> = records(wad, lump, 2)?.map(|r| r.short(0)).collect();
        let &[orgx, orgy, width, height, ..] = &lump[..] else {
            return Err("the block map has no header".into());
        };
        let blocks = usize::try_from(width)
            .ok()
            .zip(usize::try_from(height).ok())
            .map(|(w, h)| w * h)
            .filter(|n| n + 4 <= lump.len())
            .ok_or("the block map is too short")?;
        Ok(BlockMap {
            orgx: Fixed::from(orgx) << FRACBITS,
            orgy: Fixed::from(orgy) << FRACBITS,
            width: width.into(),
            height: height.into(),
            links: vec![None; blocks],
            lump,
        })
    }

    /// `blockmap`: where in `lump` the list of lines of each block starts.
    pub fn offsets(&self) -> &[i16] {
        self.lump.get(4..4 + self.links.len()).unwrap_or_default()
    }

    /// The number of the block at a point, if there is one.
    pub fn block_at(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let x = x.wrapping_sub(self.orgx) >> MAPBLOCKSHIFT;
        let y = y.wrapping_sub(self.orgy) >> MAPBLOCKSHIFT;
        self.block(x, y)
    }

    /// The number of the block in this column and row, if there is one. It can
    /// be too high for `links` after `Game::intercepts_overrun`.
    pub fn block(&self, x: i32, y: i32) -> Option<usize> {
        ((0..self.width).contains(&x) && (0..self.height).contains(&y))
            .then_some((y * self.width + x) as usize)
    }
}

/// `P_LoadThings`: the things in lump `lump`, before any is left out.
pub fn load_things(wad: &Wad, lump: usize) -> Result<Vec<MapThing>, String> {
    Ok(records(wad, lump, 10)?
        .map(|r| MapThing {
            x: r.short(0),
            y: r.short(2),
            angle: r.short(4),
            kind: r.short(6),
            options: r.short(8),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(dx: Fixed, dy: Fixed) -> Node {
        Node {
            x: 0,
            y: 0,
            dx: dx << FRACBITS,
            dy: dy << FRACBITS,
            bbox: [[0; 4]; 2],
            children: [0; 2],
        }
    }

    #[test]
    fn sides_of_a_partition_line() {
        let side = |n: Node, x: i32, y: i32| n.point_on_side(x << FRACBITS, y << FRACBITS);
        // Straight up: the front is on the right, the line itself is behind.
        assert_eq!([1, 0, -1].map(|x| side(node(0, 8), x, 0)), [0, 1, 1]);
        assert_eq!([1, 0, -1].map(|x| side(node(0, -8), x, 0)), [1, 0, 0]);
        assert_eq!([1, 0, -1].map(|y| side(node(8, 0), 0, y)), [1, 0, 0]);
        // Diagonal, decided by the signs and by the products.
        assert_eq!([(4, -4), (-4, 4)].map(|(x, y)| side(node(8, 8), x, y)), [0, 1]);
        assert_eq!([(4, 2), (2, 4), (3, 3)].map(|(x, y)| side(node(8, 8), x, y)), [0, 1, 1]);
    }

    #[test]
    fn one_point_sets_one_edge_of_a_box() {
        let mut b = [Fixed::MIN, Fixed::MAX, Fixed::MAX, Fixed::MIN];
        add_to_box(&mut b, Vertex { x: 5, y: 6 });
        assert_eq!(b, [Fixed::MIN, 6, 5, Fixed::MIN]);
        add_to_box(&mut b, Vertex { x: 5, y: 7 });
        assert_eq!(b, [7, 6, 5, 5]);
    }

    #[test]
    fn blocks_end_at_the_edge_of_the_map() {
        let map = BlockMap {
            orgx: -8 << FRACBITS,
            width: 2,
            height: 1,
            ..BlockMap::default()
        };
        let at = |x: i32, y: i32| map.block_at(x << FRACBITS, y << FRACBITS);
        assert_eq!([at(-9, 0), at(-8, 0), at(120, 127)], [None, Some(0), Some(1)]);
        assert_eq!([at(248, 0), at(0, 128), at(0, -1)], [None; 3]);
    }
}
