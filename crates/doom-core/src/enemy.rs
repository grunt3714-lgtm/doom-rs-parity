//! Monsters (`p_enemy.c`): so far only what happens in games without them,
//! too. The eye of the last boss looks for the player, and the player and
//! barrels are hurt and die.

use crate::{
    fixed::{approx_distance, FRACUNIT},
    game::{Game, GameMode},
    info::{MF_AMBUSH, MF_SHOOTABLE, MF_SOLID, MT_CYBORG, MT_SPIDER},
    sounds::*,
    stop::Stop,
    tables::{point_to_angle2, ANG270, ANG90},
    thinker::ThinkerId,
    unported::SoundOrigin,
};

const MELEERANGE: i32 = 64 * FRACUNIT;

impl Game {
    /// `A_Look`: stay until the player is seen or heard.
    pub(crate) fn look(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let a = &mut self.thinkers[actor];
        a.threshold = 0;
        let (kind, ambush) = (a.kind, a.flags & MF_AMBUSH != 0);
        let sector = self.level.subsectors[a.subsector].sector;
        let heard = self.level.sectors[sector]
            .soundtarget
            .filter(|&t| self.thinkers.mobj(t).is_some_and(|t| t.flags & MF_SHOOTABLE != 0));
        if heard.is_some() {
            self.thinkers[actor].target = heard;
        }
        let awake = match heard {
            // Those in ambush wait until they see it.
            Some(target) if ambush => self.check_sight(actor, target)?,
            heard => heard.is_some(),
        };
        if !awake && !self.look_for_players(actor, false)? {
            return Ok(());
        }

        let (seesound, seestate) = {
            let info = &self.defs.mobjinfo[kind];
            (info.seesound, info.seestate)
        };
        if seesound != 0 {
            let sound = match seesound {
                SFX_POSIT1..=SFX_POSIT3 => SFX_POSIT1 + self.random.p_random() % 3,
                SFX_BGSIT1..=SFX_BGSIT2 => SFX_BGSIT1 + self.random.p_random() % 2,
                sound => sound,
            };
            let origin = match kind {
                MT_SPIDER | MT_CYBORG => SoundOrigin::Nowhere,
                _ => SoundOrigin::Thing(actor),
            };
            self.start_sound(origin, sound);
        }
        self.set_mobj_state(actor, seestate)?;
        Ok(())
    }

    /// `A_Pain`
    pub(crate) fn pain(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let sound = self.defs.mobjinfo[self.thinkers[actor].kind].painsound;
        if sound != 0 {
            self.start_sound(SoundOrigin::Thing(actor), sound);
        }
        Ok(())
    }

    /// `A_PlayerScream`: DOOM II has another one for a hard death.
    pub(crate) fn player_scream(&mut self, mo: ThinkerId) -> Result<(), Stop> {
        let hard = self.mode == GameMode::Commercial && self.thinkers[mo].health < -50;
        let sound = if hard { SFX_PDIEHI } else { SFX_PLDETH };
        self.start_sound(SoundOrigin::Thing(mo), sound);
        Ok(())
    }

    /// `A_XScream`: torn to pieces.
    pub(crate) fn xscream(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        self.start_sound(SoundOrigin::Thing(actor), SFX_SLOP);
        Ok(())
    }

    /// `A_Scream`
    pub(crate) fn scream(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let kind = self.thinkers[actor].kind;
        let sound = match self.defs.mobjinfo[kind].deathsound {
            0 => return Ok(()),
            SFX_PODTH1..=SFX_PODTH3 => SFX_PODTH1 + self.random.p_random() % 3,
            SFX_BGDTH1..=SFX_BGDTH2 => SFX_BGDTH1 + self.random.p_random() % 2,
            sound => sound,
        };
        let origin = match kind {
            MT_SPIDER | MT_CYBORG => SoundOrigin::Nowhere,
            _ => SoundOrigin::Thing(actor),
        };
        self.start_sound(origin, sound);
        Ok(())
    }

    /// `A_Fall`: one can walk over it now.
    pub(crate) fn fall(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        self.thinkers[actor].flags &= !MF_SOLID;
        Ok(())
    }

    /// `P_LookForPlayers`. Unless `all_around`, one behind its back is not
    /// noticed, if not very close.
    pub(crate) fn look_for_players(
        &mut self,
        actor: ThinkerId,
        all_around: bool,
    ) -> Result<bool, Stop> {
        let player = self.player_mo();
        let stop = (self.thinkers[actor].lastlook - 1) & 3;
        let mut looks = 0;
        // Each turn is for one of four players. Only the first plays.
        loop {
            if self.thinkers[actor].lastlook == 0 {
                if looks == 2 || stop == 0 {
                    return Ok(false);
                }
                looks += 1;
                if self.player.health > 0
                    && self.check_sight(actor, player)?
                    && (all_around || self.notices(actor, player))
                {
                    self.thinkers[actor].target = Some(player);
                    return Ok(true);
                }
            }
            let a = &mut self.thinkers[actor];
            a.lastlook = (a.lastlook + 1) & 3;
        }
    }

    /// Whether `target` is before `actor`, or in reach.
    fn notices(&self, actor: ThinkerId, target: ThinkerId) -> bool {
        let (a, t) = (&self.thinkers[actor], &self.thinkers[target]);
        let angle = point_to_angle2(a.x, a.y, t.x, t.y).wrapping_sub(a.angle);
        let behind = angle > ANG90 && angle < ANG270;
        !behind || approx_distance(t.x.wrapping_sub(a.x), t.y.wrapping_sub(a.y)) <= MELEERANGE
    }

    /// `P_CheckSight`: whether `from` can see any part of `to`. The REJECT
    /// table knows many pairs of sectors for which it never can.
    pub(crate) fn check_sight(&mut self, from: ThinkerId, to: ThinkerId) -> Result<bool, Stop> {
        let sector = |id| self.level.subsectors[self.thinkers[id].subsector].sector;
        let pair = sector(from) * self.level.sectors.len() + sector(to);
        if self.level.reject[pair >> 3] & (1 << (pair & 7)) != 0 {
            return Ok(false);
        }
        self.line_of_sight(from, to)
    }
}
