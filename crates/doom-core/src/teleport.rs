//! Teleporters (`p_telept.c`).

use crate::{
    game::Game,
    info::{MF_MISSILE, MT_TELEPORTMAN, MT_TFOG},
    sounds::SFX_TELEPT,
    stop::Stop,
    tables::{finecosine, ANGLETOFINESHIFT, FINESINE},
    thinker::{Thinker, ThinkerId},
    sound::SoundOrigin,
};

impl Game {
    /// `EV_Teleport`: puts a thing where the first landing is in the sectors
    /// with the tag of the line. Whether it is there now.
    pub(crate) fn teleport(
        &mut self,
        line: usize,
        side: usize,
        thing: ThinkerId,
    ) -> Result<bool, Stop> {
        // Not from behind, so that one can get out.
        if self.thinkers[thing].flags & MF_MISSILE != 0 || side == 1 {
            return Ok(false);
        }
        let sectors = self.sectors_tagged_by(line);
        let landing = |&sector: &usize| {
            self.thinkers.iter().find_map(|(_, thinker)| match thinker {
                Thinker::Mobj(m) if m.kind == MT_TELEPORTMAN => {
                    let there = self.level.subsectors[m.subsector].sector == sector;
                    there.then_some((m.x, m.y, m.angle))
                }
                _ => None,
            })
        };
        let Some((x, y, angle)) = sectors.iter().find_map(landing) else {
            return Ok(false);
        };

        let mobj = &self.thinkers[thing];
        let old = (mobj.x, mobj.y, mobj.z);
        if !self.teleport_move(thing, x, y)? {
            return Ok(false);
        }
        let mobj = &mut self.thinkers[thing];
        mobj.z = mobj.floorz;
        let (z, is_player) = (mobj.z, mobj.player.is_some());
        if let Some(player) = mobj.player {
            let player = &mut self.players[player];
            player.viewz = z.wrapping_add(player.viewheight);
        }

        let fine = (angle >> ANGLETOFINESHIFT) as usize;
        let before = (
            x.wrapping_add(finecosine(fine).wrapping_mul(20)),
            y.wrapping_add(FINESINE[fine].wrapping_mul(20)),
            z,
        );
        for (x, y, z) in [old, before] {
            let fog = self.spawn_mobj(x, y, z, MT_TFOG);
            self.start_sound(SoundOrigin::Thing(fog), SFX_TELEPT);
        }

        let mobj = &mut self.thinkers[thing];
        if is_player {
            // It does not move for a while.
            mobj.reactiontime = 18;
        }
        mobj.angle = angle;
        (mobj.momx, mobj.momy, mobj.momz) = (0, 0, 0);
        Ok(true)
    }
}
