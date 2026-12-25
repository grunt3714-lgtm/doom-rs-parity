//! Monsters (`p_enemy.c`): so far only what happens in games without them,
//! too. The eye of the last boss looks for the player and hears shots, and the
//! player and barrels are hurt, die and explode. Monsters that see the player stop the program, as
//! what they do then is not ported yet.

use crate::{
    attack::MELEERANGE,
    fixed::approx_distance,
    game::{Game, GameMode, SK_EASY},
    info::*,
    level::{ML_SOUNDBLOCK, ML_TWOSIDED},
    sounds::*,
    stop::Stop,
    tables::{point_to_angle2, ANG270, ANG90},
    thinker::ThinkerId,
    unported::SoundOrigin,
};

/// The room in `braintargets`.
const MAXBRAINTARGETS: usize = 32;

impl Game {
    /// `P_NoiseAlert`: `target` can be heard at the place of `emitter`, and
    /// from there on through every opening.
    pub(crate) fn noise_alert(&mut self, target: ThinkerId, emitter: ThinkerId) {
        self.validcount = self.validcount.wrapping_add(1);
        let sector = self.level.subsectors[self.thinkers[emitter].subsector].sector;
        self.recursive_sound(sector, 0, target);
    }

    /// `P_RecursiveSound`: `muffled` counts the lines on the way that let only
    /// one noise through.
    fn recursive_sound(&mut self, sector: usize, muffled: i32, target: ThinkerId) {
        let sec = &mut self.level.sectors[sector];
        if sec.validcount == self.validcount && sec.soundtraversed <= muffled + 1 {
            return;
        }
        sec.validcount = self.validcount;
        sec.soundtraversed = muffled + 1;
        sec.soundtarget = Some(target);

        for i in 0..self.level.sectors[sector].lines.len() {
            let line = self.level.sectors[sector].lines[i];
            let ld = self.level.lines[line];
            if ld.flags & ML_TWOSIDED == 0 || self.line_opening(line).range <= 0 {
                continue;
            }
            // Behind an opening there is a sector.
            let other = match ld.backsector {
                Some(back) if ld.frontsector == sector => back,
                _ => ld.frontsector,
            };
            if ld.flags & ML_SOUNDBLOCK == 0 {
                self.recursive_sound(other, muffled, target);
            } else if muffled == 0 {
                self.recursive_sound(other, 1, target);
            }
        }
    }

    /// `A_Explode`: a rocket or a barrel. `target` is who fired it or who hit
    /// it before.
    pub(crate) fn explode(&mut self, thing: ThinkerId) -> Result<(), Stop> {
        self.radius_attack(thing, self.thinkers[thing].target, 128)
    }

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
            Some(target) if ambush => self.check_sight(actor, target),
            heard => heard.is_some(),
        };
        if !awake && !self.look_for_players(actor, false) {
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

    /// `A_BrainAwake`: finds the places where cubes can go.
    pub(crate) fn brain_awake(&mut self) -> Result<(), Stop> {
        self.braintargeton = 0;
        self.braintargets = self
            .thinkers
            .iter()
            .filter(|(id, _)| {
                let mobj = self.thinkers.mobj(*id);
                mobj.is_some_and(|m| m.kind == MT_BOSSTARGET)
            })
            .map(|(id, _)| id)
            .collect();
        if self.braintargets.len() > MAXBRAINTARGETS {
            return Stop::unported("A_BrainAwake with more than 32 targets");
        }
        self.start_sound(SoundOrigin::Nowhere, SFX_BOSSIT);
        Ok(())
    }

    /// `A_BrainSpit`: sends a cube to the next place.
    pub(crate) fn brain_spit(&mut self, mo: ThinkerId) -> Result<(), Stop> {
        self.brain_easy = !self.brain_easy;
        if self.skill <= SK_EASY && !self.brain_easy {
            return Ok(());
        }
        let Some(&target) = self.braintargets.get(self.braintargeton) else {
            let message = "A_BrainSpit: numbraintargets was 0 (vanilla crashes here)";
            return Err(message.to_string().into());
        };
        self.braintargeton = (self.braintargeton + 1) % self.braintargets.len();

        let cube = self.spawn_missile(mo, target, MT_SPAWNSHOT)?;
        let distance = self.thinkers[target].y.wrapping_sub(self.thinkers[mo].y);
        let c = &mut self.thinkers[cube];
        c.target = Some(target);
        let tics = self.defs.states[c.state as usize].tics;
        let flight = distance.checked_div(c.momy).and_then(|n| n.checked_div(tics));
        c.reactiontime = flight.ok_or_else(|| "A_BrainSpit: division by zero".to_string())?;
        self.start_sound(SoundOrigin::Nowhere, SFX_BOSPIT);
        Ok(())
    }

    /// `A_SpawnSound`: a cube that flies.
    pub(crate) fn spawn_sound(&mut self, mo: ThinkerId) -> Result<(), Stop> {
        self.start_sound(SoundOrigin::Thing(mo), SFX_BOSCUB);
        self.spawn_fly(mo)
    }

    /// `A_SpawnFly`: a cube becomes a monster where it was sent.
    pub(crate) fn spawn_fly(&mut self, mo: ThinkerId) -> Result<(), Stop> {
        let cube = &mut self.thinkers[mo];
        cube.reactiontime = cube.reactiontime.wrapping_sub(1);
        if cube.reactiontime != 0 {
            return Ok(());
        }
        // Without a target it is the middle of the map.
        let target = cube.target.and_then(|t| self.thinkers.mobj(t));
        let (x, y, z) = target.map_or((0, 0, 0), |t| (t.x, t.y, t.z));
        let fog = self.spawn_mobj(x, y, z, MT_SPAWNFIRE);
        self.start_sound(SoundOrigin::Thing(fog), SFX_TELEPT);

        let kind = match self.random.p_random() {
            ..=49 => MT_TROOP,
            50..=89 => MT_SERGEANT,
            90..=119 => MT_SHADOWS,
            120..=129 => MT_PAIN,
            130..=159 => MT_HEAD,
            160..=161 => MT_VILE,
            162..=171 => MT_UNDEAD,
            172..=191 => MT_BABY,
            192..=221 => MT_FATSO,
            222..=245 => MT_KNIGHT,
            _ => MT_BRUISER,
        };
        let monster = self.spawn_mobj(x, y, z, kind);
        if self.look_for_players(monster, true) {
            let seestate = self.defs.mobjinfo[kind].seestate;
            self.set_mobj_state(monster, seestate)?;
        }
        // Whatever is there dies.
        self.teleport_move(monster, x, y)?;
        self.remove_mobj(mo);
        Ok(())
    }

    /// `P_LookForPlayers`. Unless `all_around`, one behind its back is not
    /// noticed, if not very close.
    pub(crate) fn look_for_players(
        &mut self,
        actor: ThinkerId,
        all_around: bool,
    ) -> bool {
        let player = self.player_mo();
        let stop = (self.thinkers[actor].lastlook - 1) & 3;
        let mut looks = 0;
        // Each turn is for one of four players. Only the first plays.
        loop {
            if self.thinkers[actor].lastlook == 0 {
                if looks == 2 || stop == 0 {
                    return false;
                }
                looks += 1;
                if self.player.health > 0
                    && self.check_sight(actor, player)
                    && (all_around || self.notices(actor, player))
                {
                    self.thinkers[actor].target = Some(player);
                    return true;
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
}
