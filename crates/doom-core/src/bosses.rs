//! Bosses (`p_enemy.c`): what their death does to the level, and the last one
//! with the cubes that it sends.

use crate::{
    fixed::{Fixed, FRACUNIT},
    floors::FloorKind,
    game::{Game, GameMode, SK_EASY},
    info::*,
    mobj::Mobj,
    sounds::*,
    spec::DoorKind,
    stop::Stop,
    thinker::ThinkerId,
    sound::SoundOrigin,
};

/// The room in `braintargets`.
const MAXBRAINTARGETS: usize = 32;

impl Game {
    /// Whether `mo` was the last of its kind that lived.
    fn is_last_of_its_kind(&self, mo: ThinkerId) -> bool {
        let kind = self.thinkers[mo].kind;
        let mut others = self.thinkers.iter().filter(|&(id, _)| id != mo);
        !others.any(|(id, _)| {
            let other = self.thinkers.mobj(id);
            other.is_some_and(|m| m.kind == kind && m.health > 0)
        })
    }

    /// `A_KeenDie`: the last of them opens a door.
    pub(crate) fn keen_die(&mut self, mo: ThinkerId) -> Result<(), Stop> {
        self.fall(mo)?;
        if self.is_last_of_its_kind(mo) {
            self.do_tagged_door(666, DoorKind::Open);
        }
        Ok(())
    }

    /// `CheckBossEnd`: whether the death of such a monster matters in this
    /// level of DOOM. The Ultimate DOOM looks more closely than the others.
    fn is_boss_here(&self, kind: usize) -> bool {
        if self.mode != GameMode::Retail {
            return self.map == 8 && (kind != MT_BRUISER || self.episode == 1);
        }
        match (self.episode, self.map) {
            (1, 8) => kind == MT_BRUISER,
            (2, 8) | (4, 6) => kind == MT_CYBORG,
            (3, 8) | (4, 8) => kind == MT_SPIDER,
            (1..=4, _) => false,
            (_, map) => map == 8,
        }
    }

    /// `A_BossDeath`: the last one opens the way, or ends the level.
    pub(crate) fn boss_death(&mut self, mo: ThinkerId) -> Result<(), Stop> {
        let kind = self.thinkers[mo].kind;
        let commercial = self.mode == GameMode::Commercial;
        let matters = if commercial {
            self.map == 7 && matches!(kind, MT_FATSO | MT_BABY)
        } else {
            self.is_boss_here(kind)
        };
        // The dead do not win.
        let alive = self.who_plays().any(|i| self.players[i].health > 0);
        if !matters || !alive || !self.is_last_of_its_kind(mo) {
            return Ok(());
        }
        match (commercial, self.episode, self.map) {
            (true, ..) if kind == MT_FATSO => {
                self.do_tagged_floor(666, FloorKind::LowerToLowest)?;
            }
            (true, ..) => _ = self.do_tagged_floor(667, FloorKind::RaiseToTexture)?,
            (_, 1, _) | (_, 4, 8) => _ = self.do_tagged_floor(666, FloorKind::LowerToLowest)?,
            (_, 4, 6) => _ = self.do_tagged_door(666, DoorKind::BlazeOpen),
            _ => self.exit_level(),
        }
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

        let cube = self.spawn_missile(mo, Some(target), MT_SPAWNSHOT)?;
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
        let target = cube.target.map(|t| &self.thinkers[t]);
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
        // Whatever is there dies. One that saw the player has made a step.
        let Mobj { x, y, .. } = self.thinkers[monster];
        self.teleport_move(monster, x, y)?;
        self.remove_mobj(mo);
        Ok(())
    }

    /// `A_BrainPain`
    pub(crate) fn brain_pain(&mut self) -> Result<(), Stop> {
        self.start_sound(SoundOrigin::Nowhere, SFX_BOSPN);
        Ok(())
    }

    /// One of the explosions around the last boss: a rocket that has hit
    /// something already.
    fn brain_explosion(&mut self, x: Fixed, y: Fixed) -> Result<(), Stop> {
        let z = 128 + self.random.p_random() * 2 * FRACUNIT;
        let th = self.spawn_mobj(x, y, z, MT_ROCKET);
        self.thinkers[th].momz = self.random.p_random() * 512;
        self.set_mobj_state(th, S_BRAINEXPLODE1)?;
        let sooner = self.random.p_random() & 7;
        let th = &mut self.thinkers[th];
        th.tics = th.tics.wrapping_sub(sooner).max(1);
        Ok(())
    }

    /// `A_BrainScream`: a row of explosions before it.
    pub(crate) fn brain_scream(&mut self, mo: ThinkerId) -> Result<(), Stop> {
        let mo = &self.thinkers[mo];
        let y = mo.y.wrapping_sub(320 * FRACUNIT);
        let end = mo.x.wrapping_add(320 * FRACUNIT);
        let mut x = mo.x.wrapping_sub(196 * FRACUNIT);
        while x < end {
            self.brain_explosion(x, y)?;
            x = x.wrapping_add(8 * FRACUNIT);
        }
        self.start_sound(SoundOrigin::Nowhere, SFX_BOSDTH);
        Ok(())
    }

    /// `A_BrainExplode`: another one near the last.
    pub(crate) fn brain_explode(&mut self, mo: ThinkerId) -> Result<(), Stop> {
        let mo = &self.thinkers[mo];
        let (x, y) = (mo.x, mo.y);
        let x = x.wrapping_add(self.random.p_sub_random() * 2048);
        self.brain_explosion(x, y)
    }

    /// `A_BrainDie`
    pub(crate) fn brain_die(&mut self) -> Result<(), Stop> {
        self.exit_level();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        tests::{room, PLAYER},
        GameAction,
    };

    #[test]
    fn only_the_last_boss_of_its_level_matters() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        let kinds = [MT_BRUISER, MT_CYBORG, MT_SPIDER];
        let mut matters = |mode, episode, map| {
            (g.mode, g.episode, g.map) = (mode, episode, map);
            kinds.map(|kind| g.is_boss_here(kind))
        };
        assert_eq!(matters(GameMode::Retail, 1, 8), [true, false, false]);
        assert_eq!(matters(GameMode::Retail, 2, 8), [false, true, false]);
        assert_eq!(matters(GameMode::Retail, 4, 6), [false, true, false]);
        assert_eq!(matters(GameMode::Retail, 3, 7), [false; 3]);
        // Before the fourth episode any of them would do.
        assert_eq!(matters(GameMode::Shareware, 1, 8), [true; 3]);
        assert_eq!(matters(GameMode::Registered, 2, 8), [false, true, true]);
    }

    #[test]
    fn the_last_cyberdemon_ends_the_level() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        (g.mode, g.episode, g.map) = (GameMode::Retail, 2, 8);
        let [first, last] = [100, 200].map(|x| g.spawn_mobj(x * FRACUNIT, 0, 0, MT_CYBORG));
        g.thinkers[first].health = 0;
        g.boss_death(first).unwrap();
        assert_eq!(g.action, GameAction::Nothing);
        g.thinkers[last].health = 0;
        g.players[g.who].health = 0;
        g.boss_death(last).unwrap();
        assert_eq!(g.action, GameAction::Nothing);
        g.players[g.who].health = 1;
        g.boss_death(last).unwrap();
        assert_eq!(g.action, GameAction::Completed);
    }

    #[test]
    fn the_last_boss_of_a_loaded_game_spits_at_its_old_targets() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.spawn_mobj(64 * FRACUNIT, 16 * FRACUNIT, 0, MT_BOSSSPIT);
        let places = [100, 120].map(|y| (40 * FRACUNIT, y * FRACUNIT));
        for (x, y) in places {
            g.spawn_mobj(x, y, 0, MT_BOSSTARGET);
        }
        g.brain_awake().unwrap();
        let spit_at = |g: &mut Game| {
            let eye = |(id, _): &(ThinkerId, _)| {
                g.thinkers.mobj(*id).is_some_and(|m| m.kind == MT_BOSSSPIT)
            };
            let eye = g.thinkers.iter().find(eye).unwrap().0;
            g.brain_spit(eye).unwrap();
            let cube = g.thinkers.mobjs().filter(|m| m.kind == MT_SPAWNSHOT).last().unwrap();
            let target = &g.thinkers[cube.target.unwrap()];
            assert_eq!(target.kind, MT_BOSSTARGET);
            (target.x, target.y)
        };
        assert_eq!(spit_at(&mut g), places[0]);
        g.save_slot = 1;
        g.do_save_game().unwrap();
        // It goes on with the next one, also when loaded again.
        for place in [places[1], places[0]] {
            g.load_game(1);
            g.do_load_game().unwrap();
            assert_eq!(spit_at(&mut g), place);
        }
    }
}
