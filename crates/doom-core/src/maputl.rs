//! Geometry of lines, and walks over the block map (`p_maputl.c`). The links
//! between things and blocks are in `mobj`.

use crate::{
    fixed::{self, Fixed, FRACBITS, FRACUNIT},
    game::Game,
    level::{
        BlockMap, Level, Line, SlopeType, BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP, MAPBLOCKSHIFT,
    },
    mobj::Mobj,
    stop::Stop,
    thinker::ThinkerId,
};

const MAPBLOCKSIZE: Fixed = 128 * FRACUNIT;
/// `MAPBTOFRAC`: shift from a distance to a fraction of a block.
const MAPBTOFRAC: u32 = MAPBLOCKSHIFT - FRACBITS;

/// The room for lines and things on a trace in DOOM.
const MAXINTERCEPTS_ORIGINAL: usize = 128;
/// The room in the reference. What it writes after that is lost memory.
const MAXINTERCEPTS: usize = MAXINTERCEPTS_ORIGINAL + 61;

/// `divline_t`: a line from a point, as far as its deltas.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Divline {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

/// `intercept_t`, for a line: where on its way a trace crosses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Intercept {
    pub frac: Fixed,
    pub line: usize,
}

/// What a trace meets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    Line(usize),
    Thing(ThinkerId),
}

/// `opentop`, `openbottom`, `openrange` and `lowfloor`: the hole between the
/// sectors on both sides of a line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Opening {
    pub top: Fixed,
    pub bottom: Fixed,
    pub range: Fixed,
    /// The lower one of the two floors.
    pub lowfloor: Fixed,
}

impl Divline {
    /// `P_PointOnDivlineSide`: 0 is the front.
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
                let left = fixed::mul(self.dy >> 8, dx >> 8);
                let right = fixed::mul(dy >> 8, self.dx >> 8);
                right >= left
            }
        };
        usize::from(back)
    }

    /// `P_InterceptVector`: how far along this line `other` crosses it, or 0
    /// if they are parallel.
    pub fn intercept(&self, other: &Divline) -> Fixed {
        let den = fixed::mul(other.dy >> 8, self.dx)
            .wrapping_sub(fixed::mul(other.dx >> 8, self.dy));
        if den == 0 {
            return 0;
        }
        let num = fixed::mul(other.x.wrapping_sub(self.x) >> 8, other.dy)
            .wrapping_add(fixed::mul(self.y.wrapping_sub(other.y) >> 8, other.dx));
        fixed::div(num, den)
    }
}

impl BlockMap {
    /// Where in `lump` the list of lines of a block starts, if the block is on
    /// the map.
    fn line_list(&self, x: i32, y: i32) -> Option<usize> {
        let block = self.block(x, y)?;
        usize::try_from(*self.offsets().get(block)?).ok()
    }
}

impl Level {
    /// `P_PointOnLineSide`: 0 is the front.
    pub fn point_on_line_side(&self, x: Fixed, y: Fixed, line: &Line) -> usize {
        let v1 = self.vertexes[line.v1];
        let back = if line.dx == 0 {
            if x <= v1.x {
                line.dy > 0
            } else {
                line.dy < 0
            }
        } else if line.dy == 0 {
            if y <= v1.y {
                line.dx < 0
            } else {
                line.dx > 0
            }
        } else {
            let left = fixed::mul(line.dy >> FRACBITS, x.wrapping_sub(v1.x));
            let right = fixed::mul(y.wrapping_sub(v1.y), line.dx >> FRACBITS);
            right >= left
        };
        usize::from(back)
    }

    /// `P_BoxOnLineSide`, or `None` if the line goes through the box.
    pub fn box_on_line_side(&self, bbox: &[Fixed; 4], line: &Line) -> Option<usize> {
        let v1 = self.vertexes[line.v1];
        let side = |x: usize, y: usize| self.point_on_line_side(bbox[x], bbox[y], line);
        let (a, b) = match line.slopetype {
            SlopeType::Horizontal => {
                let back = |edge: usize| usize::from((bbox[edge] > v1.y) != (line.dx < 0));
                (back(BOXTOP), back(BOXBOTTOM))
            }
            SlopeType::Vertical => {
                let back = |edge: usize| usize::from((bbox[edge] < v1.x) != (line.dy < 0));
                (back(BOXRIGHT), back(BOXLEFT))
            }
            SlopeType::Positive => (side(BOXLEFT, BOXTOP), side(BOXRIGHT, BOXBOTTOM)),
            SlopeType::Negative => (side(BOXRIGHT, BOXTOP), side(BOXLEFT, BOXBOTTOM)),
        };
        (a == b).then_some(a)
    }
}

impl Game {
    /// `P_LineOpening`. Behind a line without a second side nothing is open,
    /// and the heights stay those of the line before.
    pub(crate) fn line_opening(&mut self, line: usize) -> Opening {
        let line = &self.level.lines[line];
        match line.backsector {
            None => self.opening.range = 0,
            Some(back) => {
                let front = &self.level.sectors[line.frontsector];
                let back = &self.level.sectors[back];
                let top = front.ceilingheight.min(back.ceilingheight);
                let bottom = front.floorheight.max(back.floorheight);
                self.opening = Opening {
                    top,
                    bottom,
                    range: top.wrapping_sub(bottom),
                    lowfloor: front.floorheight.min(back.floorheight),
                };
            }
        }
        self.opening
    }

    /// `P_BlockLinesIterator`: calls `f` for the lines in a block that had no
    /// call since `validcount` changed, until it says no. Whether it never did.
    pub(crate) fn each_line_in_block(
        &mut self,
        x: i32,
        y: i32,
        mut f: impl FnMut(&mut Game, usize) -> bool,
    ) -> bool {
        let list = self.level.blockmap.line_list(x, y);
        for at in list.into_iter().flat_map(|start| start..) {
            let line = self.level.blockmap.lump.get(at).copied();
            // -1 ends the list.
            let Some(line) = line.and_then(|l| usize::try_from(l).ok()) else {
                break;
            };
            let ld = &mut self.level.lines[line];
            if ld.validcount != self.validcount {
                ld.validcount = self.validcount;
                if !f(self, line) {
                    return false;
                }
            }
        }
        true
    }

    /// `P_BlockThingsIterator`: calls `f` for the things in a block until it
    /// says no. Whether it never did. `f` may remove the thing it gets.
    pub(crate) fn each_thing_in_block(
        &mut self,
        x: i32,
        y: i32,
        mut f: impl FnMut(&mut Game, ThinkerId) -> Result<bool, Stop>,
    ) -> Result<bool, Stop> {
        let map = &self.level.blockmap;
        let mut turn = map.block(x, y).and_then(|b| *map.links.get(b)?);
        while let Some(id) = turn {
            let next = self.thinkers.mobj(id).and_then(|m| m.bnext);
            if !f(self, id)? {
                return Ok(false);
            }
            // The next one may be another now, but not after one that is gone.
            turn = self.thinkers.mobj(id).map_or(next, |m| m.bnext);
        }
        Ok(true)
    }

    /// `PIT_AddLineIntercepts`: where the trace crosses the line.
    fn line_intercept(&self, line: usize) -> Option<Fixed> {
        let trace = &self.trace;
        let ld = &self.level.lines[line];
        let (v1, v2) = (self.level.vertexes[ld.v1], self.level.vertexes[ld.v2]);
        let far = 16 * FRACUNIT;
        // Two ways to say the same, for more precision.
        let is_long = [trace.dx, trace.dy].iter().any(|&d| d > far || d < -far);
        let sides = if is_long {
            [trace.point_on_side(v1.x, v1.y), trace.point_on_side(v2.x, v2.y)]
        } else {
            let end = (trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy));
            [(trace.x, trace.y), end].map(|(x, y)| self.level.point_on_line_side(x, y, ld))
        };
        if sides[0] == sides[1] {
            return None;
        }
        let frac = trace.intercept(&Divline {
            x: v1.x,
            y: v1.y,
            dx: ld.dx,
            dy: ld.dy,
        });
        // Not behind the start.
        (frac >= 0).then_some(frac)
    }

    /// `PIT_AddThingIntercepts`: where the trace crosses a thing, which counts
    /// as the diagonal of its box that lies across the trace.
    fn thing_intercept(&self, thing: ThinkerId) -> Option<Fixed> {
        let trace = &self.trace;
        let Mobj { x, y, radius, .. } = self.thinkers[thing];
        let (left, right) = (x.wrapping_sub(radius), x.wrapping_add(radius));
        let (low, high) = (y.wrapping_sub(radius), y.wrapping_add(radius));
        let (y1, y2) = if trace.dx ^ trace.dy > 0 {
            (high, low)
        } else {
            (low, high)
        };
        if trace.point_on_side(left, y1) == trace.point_on_side(right, y2) {
            return None;
        }
        let frac = trace.intercept(&Divline {
            x: left,
            y: y1,
            dx: right.wrapping_sub(left),
            dy: y2.wrapping_sub(y1),
        });
        (frac >= 0).then_some(frac)
    }

    /// `P_PathTraverse` with `PT_ADDLINES` alone.
    pub(crate) fn traverse_lines(
        &mut self,
        start: (Fixed, Fixed),
        end: (Fixed, Fixed),
        mut f: impl FnMut(&mut Game, &Intercept) -> Result<bool, Stop>,
    ) -> Result<bool, Stop> {
        self.path_traverse(start, end, false, |game, frac, hit| match hit {
            Hit::Line(line) => f(game, &Intercept { frac, line }),
            Hit::Thing(_) => Ok(true),
        })
    }

    /// `P_PathTraverse`: calls `f` for the lines between two points, and for
    /// the things if `things`, nearest first, until it says no. `f` also gets
    /// how far on the way each is.
    pub(crate) fn path_traverse(
        &mut self,
        (mut x1, mut y1): (Fixed, Fixed),
        (x2, y2): (Fixed, Fixed),
        things: bool,
        mut f: impl FnMut(&mut Game, Fixed, Hit) -> Result<bool, Stop>,
    ) -> Result<bool, Stop> {
        self.validcount = self.validcount.wrapping_add(1);
        let (orgx, orgy) = (self.level.blockmap.orgx, self.level.blockmap.orgy);
        // Do not start on the edge of a block.
        if x1.wrapping_sub(orgx) & (MAPBLOCKSIZE - 1) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if y1.wrapping_sub(orgy) & (MAPBLOCKSIZE - 1) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = Divline {
            x: x1,
            y: y1,
            dx: x2.wrapping_sub(x1),
            dy: y2.wrapping_sub(y1),
        };

        let (x1, y1) = (x1.wrapping_sub(orgx), y1.wrapping_sub(orgy));
        let (x2, y2) = (x2.wrapping_sub(orgx), y2.wrapping_sub(orgy));
        let (mut mapx, mut mapy) = (x1 >> MAPBLOCKSHIFT, y1 >> MAPBLOCKSHIFT);
        let (endx, endy) = (x2 >> MAPBLOCKSHIFT, y2 >> MAPBLOCKSHIFT);
        // For each direction the step from block to block, and where the trace
        // is on the other axis at the next edge (`yintercept`, `xintercept`).
        let (mapxstep, ystep, mut yintercept) = steps((x1, y1), (x2, y2));
        let (mapystep, xstep, mut xintercept) = steps((y1, x1), (y2, x2));

        let mut intercepts: Vec<(Fixed, Hit)> = Vec::new();
        // The original gives up after so many blocks.
        for _ in 0..64 {
            self.each_line_in_block(mapx, mapy, |game, line| {
                if let Some(frac) = game.line_intercept(line) {
                    game.intercepts_overrun(intercepts.len(), frac, true);
                    intercepts.push((frac, Hit::Line(line)));
                }
                true
            });
            if things {
                self.each_thing_in_block(mapx, mapy, |game, thing| {
                    if let Some(frac) = game.thing_intercept(thing) {
                        game.intercepts_overrun(intercepts.len(), frac, false);
                        intercepts.push((frac, Hit::Thing(thing)));
                    }
                    Ok(true)
                })?;
            }
            if (mapx, mapy) == (endx, endy) {
                break;
            }
            if yintercept >> FRACBITS == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if xintercept >> FRACBITS == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
        if intercepts.len() > MAXINTERCEPTS {
            return Stop::unported("a trace that crosses more than 189 lines and things");
        }

        // `P_TraverseIntercepts`. Of those at the same place the first that
        // was found is the first.
        intercepts.sort_by_key(|&(frac, _)| frac);
        for (frac, hit) in intercepts.into_iter().take_while(|&(frac, _)| frac <= FRACUNIT) {
            if !f(self, frac, hit)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// `InterceptsOverrun`: DOOM had room for 128 lines and things on a trace,
    /// and wrote more of them over other variables, three numbers for each:
    /// how far it is, whether it is a line, and its address. The reference
    /// does the same to those that matter. An address differs between
    /// computers, so the one that goes to `opening.top` is left out here; only
    /// a two-sided line without a second side would show it.
    fn intercepts_overrun(&mut self, found: usize, frac: Fixed, is_line: bool) {
        let map = &mut self.level.blockmap;
        match found.checked_sub(MAXINTERCEPTS_ORIGINAL + 1) {
            Some(1) => {
                self.opening.lowfloor = frac;
                self.opening.bottom = is_line.into();
            }
            Some(2) => self.opening.range = frac,
            Some(13) => self.bulletslope = is_line.into(),
            Some(18) => map.width = is_line.into(),
            Some(19) => (map.orgx, map.orgy) = (frac, is_line.into()),
            Some(20) => map.height = frac,
            _ => {}
        }
    }
}

/// How `P_PathTraverse` goes from block to block in one direction, `a`: the
/// step in blocks, what `b` changes by in one, and `b` in blocks at the first
/// edge.
fn steps((a1, b1): (Fixed, Fixed), (a2, b2): (Fixed, Fixed)) -> (i32, Fixed, Fixed) {
    let (from, to) = (a1 >> MAPBLOCKSHIFT, a2 >> MAPBLOCKSHIFT);
    let part = (a1 >> MAPBTOFRAC) & (FRACUNIT - 1);
    let slope = || fixed::div(b2.wrapping_sub(b1), a2.wrapping_sub(a1).wrapping_abs());
    let (step, partial, bstep) = match to.cmp(&from) {
        std::cmp::Ordering::Greater => (1, FRACUNIT - part, slope()),
        std::cmp::Ordering::Less => (-1, part, slope()),
        std::cmp::Ordering::Equal => (0, FRACUNIT, 256 * FRACUNIT),
    };
    let at_edge = (b1 >> MAPBTOFRAC).wrapping_add(fixed::mul(partial, bstep));
    (step, bstep, at_edge)
}
