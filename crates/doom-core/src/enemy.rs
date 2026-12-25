//! How monsters notice the player, and how they get to their target
//! (`p_enemy.c`). What they do to it is in `monsters`, and the bosses are in
//! `bosses`.

use crate::{
    attack::MELEERANGE,
    fixed::{approx_distance, Fixed, FRACBITS, FRACUNIT},
    game::{Game, SK_NIGHTMARE},
    info::*,
    level::{ML_SOUNDBLOCK, ML_TWOSIDED},
    mobj::FLOATSPEED,
    sounds::*,
    stop::Stop,
    tables::{point_to_angle2, ANG270, ANG45, ANG90},
    thinker::ThinkerId,
    sound::SoundOrigin,
};

// `dirtype_t`: where a monster goes, in steps of 45 degrees.
const DI_EAST: i32 = 0;
const DI_NORTHEAST: i32 = 1;
const DI_NORTH: i32 = 2;
const DI_NORTHWEST: i32 = 3;
const DI_WEST: i32 = 4;
const DI_SOUTHWEST: i32 = 5;
const DI_SOUTH: i32 = 6;
const DI_SOUTHEAST: i32 = 7;
/// It stands.
pub(crate) const DI_NODIR: i32 = 8;

/// `xspeed` and `yspeed`: a step of one unit in each direction.
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];

/// `opposite`
fn opposite(dir: i32) -> i32 {
    if dir == DI_NODIR {
        DI_NODIR
    } else {
        (dir + 4) & 7
    }
}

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

    /// `A_Look`: stay until the player is seen or heard.
    pub(crate) fn look(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let a = &mut self.thinkers[actor];
        a.threshold = 0;
        let (kind, ambush) = (a.kind, a.flags & MF_AMBUSH != 0);
        let sector = self.level.subsectors[a.subsector].sector;
        let heard = self.level.sectors[sector]
            .soundtarget
            .filter(|&t| self.thinkers[t].flags & MF_SHOOTABLE != 0);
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

    /// `P_LookForPlayers`. Unless `all_around`, one behind its back is not
    /// noticed, if not very close.
    pub(crate) fn look_for_players(
        &mut self,
        actor: ThinkerId,
        all_around: bool,
    ) -> bool {
        let stop = (self.thinkers[actor].lastlook - 1) & 3;
        let mut looks = 0;
        // Each turn is for one of four players.
        loop {
            let turn = self.thinkers[actor].lastlook;
            let player = &self.players[turn as usize];
            if self.in_game[turn as usize] {
                if looks == 2 || turn == stop {
                    return false;
                }
                looks += 1;
                let target = player.mo.filter(|_| player.health > 0);
                if let Some(target) = target.filter(|&t| self.check_sight(actor, t)) {
                    if all_around || self.notices(actor, target) {
                        self.thinkers[actor].target = Some(target);
                        return true;
                    }
                }
            }
            self.thinkers[actor].lastlook = (turn + 1) & 3;
        }
    }

    /// Whether `target` is before `actor`, or in reach.
    fn notices(&self, actor: ThinkerId, target: ThinkerId) -> bool {
        let (a, t) = (&self.thinkers[actor], &self.thinkers[target]);
        let angle = point_to_angle2(a.x, a.y, t.x, t.y).wrapping_sub(a.angle);
        let behind = angle > ANG90 && angle < ANG270;
        !behind || approx_distance(t.x.wrapping_sub(a.x), t.y.wrapping_sub(a.y)) <= MELEERANGE
    }

    /// `P_CheckMeleeRange`
    pub(crate) fn in_melee_range(&mut self, actor: ThinkerId) -> bool {
        let a = &self.thinkers[actor];
        let Some(target) = a.target else {
            return false;
        };
        let t = &self.thinkers[target];
        let dist = approx_distance(t.x.wrapping_sub(a.x), t.y.wrapping_sub(a.y));
        let reach = MELEERANGE - 20 * FRACUNIT;
        dist < reach.wrapping_add(self.defs.mobjinfo[t.kind].radius)
            && self.check_sight(actor, target)
    }

    /// `P_CheckMissileRange`: whether it attacks from here. The farther away,
    /// the less often.
    fn in_missile_range(&mut self, actor: ThinkerId, target: ThinkerId) -> bool {
        if !self.check_sight(actor, target) {
            return false;
        }
        let t = &self.thinkers[target];
        let (x, y) = (t.x, t.y);
        let a = &mut self.thinkers[actor];
        if a.flags & MF_JUSTHIT != 0 {
            // Fight back.
            a.flags &= !MF_JUSTHIT;
            return true;
        }
        if a.reactiontime != 0 {
            return false;
        }

        let dist = approx_distance(a.x.wrapping_sub(x), a.y.wrapping_sub(y));
        let mut dist = dist.wrapping_sub(64 * FRACUNIT);
        if self.defs.mobjinfo[a.kind].meleestate == S_NULL {
            // It can do nothing else.
            dist = dist.wrapping_sub(128 * FRACUNIT);
        }
        dist >>= FRACBITS;
        match a.kind {
            MT_VILE if dist > 14 * 64 => return false,
            // Close enough for its fists.
            MT_UNDEAD if dist < 196 => return false,
            MT_UNDEAD | MT_CYBORG | MT_SPIDER | MT_SKULL => dist >>= 1,
            _ => {}
        }
        let most = if a.kind == MT_CYBORG { 160 } else { 200 };
        self.random.p_random() >= dist.min(most)
    }

    /// Where `actor` is after a step in its direction, which has to be one.
    pub(crate) fn place_ahead(&self, actor: ThinkerId) -> (Fixed, Fixed) {
        let a = &self.thinkers[actor];
        let speed = self.defs.mobjinfo[a.kind].speed;
        let dir = a.movedir as usize;
        (
            a.x.wrapping_add(speed.wrapping_mul(XSPEED[dir])),
            a.y.wrapping_add(speed.wrapping_mul(YSPEED[dir])),
        )
    }

    /// `P_Move`: a step in the direction of `actor`. Whether it was made, or a
    /// door in the way opens.
    fn step(&mut self, actor: ThinkerId) -> Result<bool, Stop> {
        match self.thinkers[actor].movedir {
            DI_NODIR => return Ok(false),
            DI_EAST..=DI_SOUTHEAST => {}
            _ => return Err("Weird actor->movedir!".to_string().into()),
        }
        let (x, y) = self.place_ahead(actor);
        let moved = self.try_move(actor, x, y)?;
        let a = &mut self.thinkers[actor];
        let floats = a.flags & MF_FLOAT != 0;
        if moved {
            a.flags &= !MF_INFLOAT;
            if !floats {
                a.z = a.floorz;
            }
            return Ok(true);
        }

        if floats && self.mv.floatok {
            // It would fit at another height.
            a.z = if a.z < self.mv.floorz {
                a.z.wrapping_add(FLOATSPEED)
            } else {
                a.z.wrapping_sub(FLOATSPEED)
            };
            a.flags |= MF_INFLOAT;
            return Ok(true);
        }
        if self.mv.spechit.is_empty() {
            return Ok(false);
        }
        a.movedir = DI_NODIR;
        let mut opens = false;
        while let Some(line) = self.mv.spechit.pop() {
            opens |= self.use_special_line(actor, line, 0)?;
        }
        Ok(opens)
    }

    /// `P_TryWalk`: goes this way for some steps, if the first can be made.
    fn try_walk(&mut self, actor: ThinkerId, dir: i32) -> Result<bool, Stop> {
        self.thinkers[actor].movedir = dir;
        if !self.step(actor)? {
            return Ok(false);
        }
        self.thinkers[actor].movecount = self.random.p_random() & 15;
        Ok(true)
    }

    /// `P_NewChaseDir`: finds a way to the target, or any way at all.
    fn new_chase_dir(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let a = &self.thinkers[actor];
        let target = a.target.ok_or_else(|| "P_NewChaseDir: called with no target".to_string())?;
        let t = &self.thinkers[target];
        let (dx, dy) = (t.x.wrapping_sub(a.x), t.y.wrapping_sub(a.y));
        let olddir = a.movedir;
        let turnaround = opposite(olddir);

        let near = 10 * FRACUNIT;
        let mut across = match dx {
            _ if dx > near => DI_EAST,
            _ if dx < -near => DI_WEST,
            _ => DI_NODIR,
        };
        let mut along = match dy {
            _ if dy < -near => DI_SOUTH,
            _ if dy > near => DI_NORTH,
            _ => DI_NODIR,
        };

        // Straight there.
        if across != DI_NODIR && along != DI_NODIR {
            let dir = match (dy < 0, dx > 0) {
                (false, false) => DI_NORTHWEST,
                (false, true) => DI_NORTHEAST,
                (true, false) => DI_SOUTHWEST,
                (true, true) => DI_SOUTHEAST,
            };
            // The direction is taken even if it is not tried.
            self.thinkers[actor].movedir = dir;
            if dir != turnaround && self.try_walk(actor, dir)? {
                return Ok(());
            }
        }

        // One of the two first.
        if self.random.p_random() > 200 || dy.wrapping_abs() > dx.wrapping_abs() {
            std::mem::swap(&mut across, &mut along);
        }
        for dir in [across, along] {
            if dir != turnaround && dir != DI_NODIR && self.try_walk(actor, dir)? {
                return Ok(());
            }
        }
        // As before.
        if olddir != DI_NODIR && self.try_walk(actor, olddir)? {
            return Ok(());
        }

        // Anywhere, but back only if nothing else goes.
        let clockwise = self.random.p_random() & 1 == 0;
        for i in DI_EAST..=DI_SOUTHEAST {
            let dir = if clockwise { DI_SOUTHEAST - i } else { i };
            if dir != turnaround && self.try_walk(actor, dir)? {
                return Ok(());
            }
        }
        if turnaround != DI_NODIR && self.try_walk(actor, turnaround)? {
            return Ok(());
        }
        self.thinkers[actor].movedir = DI_NODIR;
        Ok(())
    }

    /// `A_Chase`: goes after the target, and attacks it.
    pub(crate) fn chase(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let a = &self.thinkers[actor];
        let info = self.defs.mobjinfo[a.kind];
        let alive = a.target.is_some_and(|t| self.thinkers[t].health > 0);
        let a = &mut self.thinkers[actor];
        if a.reactiontime != 0 {
            a.reactiontime = a.reactiontime.wrapping_sub(1);
        }
        if a.threshold != 0 {
            a.threshold = if alive { a.threshold.wrapping_sub(1) } else { 0 };
        }

        // Turn to where it goes, by 45 degrees at a time.
        if a.movedir < DI_NODIR {
            a.angle &= 7 << 29;
            let delta = a.angle.wrapping_sub((a.movedir as u32) << 29) as i32;
            if delta > 0 {
                a.angle = a.angle.wrapping_sub(ANG45);
            } else if delta < 0 {
                a.angle = a.angle.wrapping_add(ANG45);
            }
        }

        let target = self.thinkers[actor].target;
        let Some(target) = target.filter(|&t| self.thinkers[t].flags & MF_SHOOTABLE != 0) else {
            if !self.look_for_players(actor, true) {
                self.set_mobj_state(actor, info.spawnstate)?;
            }
            return Ok(());
        };

        // Not twice in a row.
        let hurries = self.skill == SK_NIGHTMARE || self.fast;
        let a = &mut self.thinkers[actor];
        if a.flags & MF_JUSTATTACKED != 0 {
            a.flags &= !MF_JUSTATTACKED;
            if !hurries {
                self.new_chase_dir(actor)?;
            }
            return Ok(());
        }

        if info.meleestate != S_NULL && self.in_melee_range(actor) {
            if info.attacksound != 0 {
                self.start_sound(SoundOrigin::Thing(actor), info.attacksound);
            }
            self.set_mobj_state(actor, info.meleestate)?;
            return Ok(());
        }
        if info.missilestate != S_NULL
            && (hurries || self.thinkers[actor].movecount == 0)
            && self.in_missile_range(actor, target)
        {
            self.set_mobj_state(actor, info.missilestate)?;
            self.thinkers[actor].flags |= MF_JUSTATTACKED;
            return Ok(());
        }

        // With more players there may be a better target.
        if self.netgame
            && self.thinkers[actor].threshold == 0
            && !self.check_sight(actor, target)
            && self.look_for_players(actor, true)
        {
            return Ok(());
        }

        let a = &mut self.thinkers[actor];
        a.movecount = a.movecount.wrapping_sub(1);
        if a.movecount < 0 || !self.step(actor)? {
            self.new_chase_dir(actor)?;
        }
        if info.activesound != 0 && self.random.p_random() < 3 {
            self.start_sound(SoundOrigin::Thing(actor), info.activesound);
        }
        Ok(())
    }

    /// `A_FaceTarget`: turns to the target, or about there if it is hard to
    /// see.
    pub(crate) fn face_target(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let Some(target) = self.thinkers[actor].target else {
            return Ok(());
        };
        let t = &self.thinkers[target];
        let (x, y, fuzzy) = (t.x, t.y, t.flags & MF_SHADOW != 0);
        let a = &mut self.thinkers[actor];
        a.flags &= !MF_AMBUSH;
        a.angle = point_to_angle2(a.x, a.y, x, y);
        if fuzzy {
            a.angle = a.angle.wrapping_add((self.random.p_sub_random() << 21) as u32);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    #[test]
    fn a_demon_comes_closer_and_bites() {
        let mut g = room(0, &[PLAYER, &[200, 200, 270, 3002, 7]]);
        g.init_new(2, 1, 1).unwrap();
        let player = g.player_mo();
        let demon = g.thinkers.iter().last().unwrap().0;
        g.thinkers[demon].target = Some(player);
        g.new_chase_dir(demon).unwrap();
        let d = &g.thinkers[demon];
        assert_eq!(d.movedir, DI_SOUTHWEST);
        assert_eq!((d.x, d.y), (200 * FRACUNIT - 470_000, 200 * FRACUNIT - 470_000));
        for _ in 0..50 {
            g.chase(demon).unwrap();
        }
        assert_eq!(g.thinkers[demon].state, g.defs.mobjinfo[MT_SERGEANT].meleestate);
        assert_eq!(opposite(DI_NORTHEAST), DI_SOUTHWEST);
    }

    #[test]
    fn a_monster_without_a_target_goes_back_to_sleep() {
        let mut g = room(0, &[PLAYER, &[200, 200, 270, 3002, 7]]);
        g.init_new(2, 1, 1).unwrap();
        g.players[g.who].health = 0;
        let demon = g.thinkers.iter().last().unwrap().0;
        g.set_mobj_state(demon, S_SARG_RUN1).unwrap();
        let info = &g.defs.mobjinfo[MT_SERGEANT];
        assert_eq!(g.thinkers[demon].state, info.spawnstate);
    }
}
