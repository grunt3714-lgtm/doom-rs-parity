//! Donuts (`EV_DoDonut` in `p_spec.c`): a pillar goes down while the ring
//! around it rises, both to the floor outside the ring.

use crate::{
    fixed::Fixed,
    floors::{Floor, FloorKind, FLOORSPEED},
    game::Game,
    thinker::Thinker,
};

/// What `DonutOverrun` finds in place of a sector where the ring ends at a
/// wall: the floor and its picture, as with Windows 98.
const NO_SECTOR: (Fixed, i16) = (0, 0x16);

impl Game {
    /// `EV_DoDonut`: whether there is any donut whose pillar stands still, even
    /// if nothing moves then.
    pub(crate) fn do_donut(&mut self, line: usize) -> bool {
        let mut any = false;
        for pillar in self.sectors_tagged_by(line) {
            let level = &self.level;
            if level.sectors[pillar].specialdata.is_some() {
                continue;
            }
            any = true;
            // The other side of the first line only, whatever is there. A wall
            // ends the search for more donuts, too.
            let first = level.sectors[pillar].lines.first();
            let Some(ring) = first.and_then(|&l| level.next_sector(l, pillar)) else {
                break;
            };
            // The back of the first line around the ring that is not the
            // pillar. That can be the ring itself.
            let mut backs = level.sectors[ring].lines.iter().map(|&l| level.lines[l].backsector);
            let Some(outside) = backs.find(|&back| back != Some(pillar)) else {
                continue;
            };
            let (height, picture) = outside.map_or(NO_SECTOR, |s| {
                let s = &level.sectors[s];
                (s.floorheight, s.floorpic)
            });

            let rising = Floor {
                kind: FloorKind::DonutRaise,
                crush: 0,
                sector: ring,
                direction: 1,
                newspecial: 0,
                texture: i32::from(picture as u16),
                floordestheight: height,
                speed: FLOORSPEED / 2,
            };
            self.add_mover(ring, Thinker::Floor(rising));
            let sinking = Floor {
                kind: FloorKind::Lower,
                sector: pillar,
                direction: -1,
                texture: 0,
                ..rising
            };
            self.add_mover(pillar, Thinker::Floor(sinking));
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        fixed::FRACUNIT,
        game::tests::{room, PLAYER},
        level::ML_TWOSIDED,
    };

    #[test]
    fn a_ring_that_ends_at_a_wall_goes_to_a_made_up_floor() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        // The first line of the pillar has nothing behind it.
        assert!(g.do_donut(0));
        assert_eq!(g.level.sectors[0].specialdata, None);

        // Now there is a ring behind it, with another tag.
        let mut ring = g.level.sectors[0].clone();
        ring.tag = 1;
        ring.lines = vec![0, 1];
        ring.floorheight = -FRACUNIT;
        g.level.sectors.push(ring);
        let line = &mut g.level.lines[0];
        line.flags |= ML_TWOSIDED;
        (line.frontsector, line.backsector) = (1, Some(0));
        assert!(g.do_donut(0));
        let movers = [0, 1].map(|s| {
            let id = g.level.sectors[s].specialdata.unwrap();
            let Some(&mut Thinker::Floor(floor)) = g.thinkers.get_mut(id) else {
                panic!("no floor");
            };
            floor
        });
        assert_eq!(movers.map(|f| (f.direction, f.floordestheight)), [(-1, 0), (1, 0)]);

        // The ring takes its picture when it is there.
        let mut rising = movers[1];
        let mut tics = 1;
        while !g.move_floor(&mut rising).unwrap() {
            tics += 1;
        }
        let ring = &g.level.sectors[1];
        assert_eq!((tics, ring.floorheight, ring.floorpic), (3, 0, 0x16));
    }
}
