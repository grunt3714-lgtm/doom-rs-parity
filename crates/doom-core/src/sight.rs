//! Whether one thing can see another (`p_sight.c`).

use crate::{
    fixed::{self, Fixed, FRACBITS},
    game::Game,
    level::{Level, ML_TWOSIDED, NF_SUBSECTOR},
    maputl::Divline,
    thinker::ThinkerId,
};

/// A look from one thing to another.
struct Sight {
    /// `strace`
    trace: Divline,
    /// `t2x` and `t2y`: the end of `trace`.
    end: (Fixed, Fixed),
    /// `sightzstart`: the height of the eyes.
    eyes: Fixed,
    /// The slopes to the top and the bottom of what is still in view.
    topslope: Fixed,
    bottomslope: Fixed,
}

/// `P_DivlineSide`: 0 is the front, 1 the back and 2 on the line, all in whole
/// units.
fn side(x: Fixed, y: Fixed, line: &Divline) -> usize {
    if line.dx == 0 {
        if x == line.x {
            2
        } else if x <= line.x {
            usize::from(line.dy > 0)
        } else {
            usize::from(line.dy < 0)
        }
    } else if line.dy == 0 {
        // A slip of the original: this should be `y`.
        if x == line.y {
            2
        } else if y <= line.y {
            usize::from(line.dx < 0)
        } else {
            usize::from(line.dx > 0)
        }
    } else {
        let dx = x.wrapping_sub(line.x) >> FRACBITS;
        let dy = y.wrapping_sub(line.y) >> FRACBITS;
        let left = (line.dy >> FRACBITS).wrapping_mul(dx);
        let right = dy.wrapping_mul(line.dx >> FRACBITS);
        match right.cmp(&left) {
            std::cmp::Ordering::Less => 0,
            std::cmp::Ordering::Equal => 2,
            std::cmp::Ordering::Greater => 1,
        }
    }
}

impl Game {
    /// `P_CheckSight`: whether `from` can see any part of `to`. The REJECT
    /// table knows many pairs of sectors for which it never can.
    pub(crate) fn check_sight(&mut self, from: ThinkerId, to: ThinkerId) -> bool {
        let (a, b) = (&self.thinkers[from], &self.thinkers[to]);
        let sector = |subsector: usize| self.level.subsectors[subsector].sector;
        let pair = sector(a.subsector) * self.level.sectors.len() + sector(b.subsector);
        if self.level.reject[pair >> 3] & (1 << (pair & 7)) != 0 {
            return false;
        }

        self.validcount = self.validcount.wrapping_add(1);
        let eyes = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut sight = Sight {
            trace: Divline {
                x: a.x,
                y: a.y,
                dx: b.x.wrapping_sub(a.x),
                dy: b.y.wrapping_sub(a.y),
            },
            end: (b.x, b.y),
            eyes,
            topslope: b.z.wrapping_add(b.height).wrapping_sub(eyes),
            bottomslope: b.z.wrapping_sub(eyes),
        };
        // Without nodes there is one subsector.
        let root = self.level.nodes.len().checked_sub(1);
        let root = root.map_or(NF_SUBSECTOR, |n| n as u16);
        sight.crosses_node(&mut self.level, root, self.validcount)
    }
}

impl Sight {
    /// `P_CrossBSPNode`: whether the look gets through this part of the level.
    fn crosses_node(&mut self, level: &mut Level, node: u16, validcount: i32) -> bool {
        if node & NF_SUBSECTOR != 0 {
            let subsector = usize::from(node & !NF_SUBSECTOR);
            return self.crosses_subsector(level, subsector, validcount);
        }
        let n = &level.nodes[usize::from(node)];
        let (children, line) = (
            n.children,
            Divline {
                x: n.x,
                y: n.y,
                dx: n.dx,
                dy: n.dy,
            },
        );
        // One that starts on the line crosses both sides.
        let near = match side(self.trace.x, self.trace.y, &line) {
            2 => 0,
            side => side,
        };
        self.crosses_node(level, children[near], validcount)
            && (near == side(self.end.0, self.end.1, &line)
                || self.crosses_node(level, children[near ^ 1], validcount))
    }

    /// `P_CrossSubsector`
    fn crosses_subsector(&mut self, level: &mut Level, subsector: usize, validcount: i32) -> bool {
        let sub = level.subsectors[subsector];
        let first = sub.firstline as usize;
        for seg in first..first + sub.numlines as usize {
            let seg = level.segs[seg];
            let line = &mut level.lines[seg.linedef];
            if line.validcount == validcount {
                continue;
            }
            line.validcount = validcount;

            let (v1, v2) = (level.vertexes[line.v1], level.vertexes[line.v2]);
            if side(v1.x, v1.y, &self.trace) == side(v2.x, v2.y, &self.trace) {
                continue;
            }
            let wall = Divline {
                x: v1.x,
                y: v1.y,
                dx: v2.x.wrapping_sub(v1.x),
                dy: v2.y.wrapping_sub(v1.y),
            };
            let (x, y) = self.end;
            if side(self.trace.x, self.trace.y, &wall) == side(x, y, &wall) {
                continue;
            }

            if line.backsector.is_none() || line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let Some(back) = seg.backsector else {
                return false;
            };
            let (front, back) = (level.sector(seg.frontsector), level.sector(back));
            let step = front.floorheight != back.floorheight;
            let arch = front.ceilingheight != back.ceilingheight;
            if !step && !arch {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = self.trace.intercept(&wall);
            let slope = |height: Fixed| fixed::div(height.wrapping_sub(self.eyes), frac);
            if step {
                self.bottomslope = self.bottomslope.max(slope(openbottom));
            }
            if arch {
                self.topslope = self.topslope.min(slope(opentop));
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_line_takes_x_for_y() {
        let line = |dx, dy| Divline { x: 5, y: 7, dx, dy };
        // On the line, but not at its height; and the other way round.
        assert_eq!(side(9, 7, &line(3, 0)), 0);
        assert_eq!(side(7, 99, &line(3, 0)), 2);
        assert_eq!(side(5, 99, &line(0, 3)), 2);
    }
}
