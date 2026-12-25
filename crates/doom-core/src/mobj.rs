//! Things: how they come into a level, move and go (`p_mobj.c`), and how they
//! are linked to it (`p_maputl.c`).

use crate::{
    attack::MELEERANGE,
    fixed::{self, approx_distance, Fixed, FRACBITS, FRACUNIT},
    game::{Game, GameAction, GameMode, PlayerState, BODYQUESIZE, CF_NOMOMENTUM, MAXPLAYERS},
    game::{SK_BABY, SK_NIGHTMARE, TICRATE},
    info::*,
    level::MapThing,
    sounds::{SFX_OOF, SFX_TELEPT},
    stop::Stop,
    tables::{finecosine, point_to_angle2, Angle, ANG45, ANGLETOFINESHIFT, FINESINE, FINETANGENT},
    thinker::{Thinker, ThinkerId},
    sound::SoundOrigin,
};

/// `ONFLOORZ`: as a height, "on the floor".
pub const ONFLOORZ: Fixed = i32::MIN;
/// `ONCEILINGZ`: as a height, "hanging from the ceiling".
pub const ONCEILINGZ: Fixed = i32::MAX;

/// `VIEWHEIGHT`
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;

/// `MOBJ_CYCLE_LIMIT`: so many states in one tic are an endless loop.
const MOBJ_CYCLE_LIMIT: u32 = 1_000_000;

const GRAVITY: Fixed = FRACUNIT;
const MAXMOVE: Fixed = 30 * FRACUNIT;
pub(crate) const FLOATSPEED: Fixed = 4 * FRACUNIT;
/// Slower things stand still.
const STOPSPEED: Fixed = 0x1000;
const FRICTION: Fixed = 0xe800;

/// Bits of `MapThing::options` besides the three for skill levels.
const MTF_AMBUSH: i16 = 8;
const MTF_MULTIPLAYER: i16 = 16;

/// `mobj_t`. Its kind's entry in `Defs::mobjinfo` is the original's `info`.
#[derive(Debug, Clone, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    /// The neighbours in the sector's list.
    pub snext: Option<ThinkerId>,
    pub sprev: Option<ThinkerId>,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    /// The neighbours in the block's list.
    pub bnext: Option<ThinkerId>,
    pub bprev: Option<ThinkerId>,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    /// `type`, an `MT_` number.
    pub kind: usize,
    pub tics: i32,
    /// An `S_` number.
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<ThinkerId>,
    pub reactiontime: i32,
    pub threshold: i32,
    /// Whether it is the player's. A level can hold more than one such thing;
    /// `Player::mo` is the one that is played.
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<ThinkerId>,
}

impl Game {
    /// `P_SetMobjState`: whether the thing is still there.
    pub(crate) fn set_mobj_state(&mut self, id: ThinkerId, mut state: i32) -> Result<bool, Stop> {
        for _ in 0..=MOBJ_CYCLE_LIMIT {
            if state == S_NULL {
                self.remove_mobj(id);
                return Ok(false);
            }
            let st = self.defs.states[state as usize];
            let mobj = &mut self.thinkers[id];
            mobj.state = state;
            mobj.tics = st.tics;
            mobj.sprite = st.sprite;
            mobj.frame = st.frame;
            if let Some(action) = st.action {
                self.mobj_action(id, action)?;
            }
            // The action may have set another state.
            if self.thinkers[id].tics != 0 {
                return Ok(true);
            }
            state = st.nextstate;
        }
        let message = "P_SetMobjState: Infinite state cycle detected!";
        Err(Stop::Fatal(message.into()))
    }

    /// `P_ExplodeMissile`
    pub(crate) fn explode_missile(&mut self, id: ThinkerId) -> Result<(), Stop> {
        let mobj = &mut self.thinkers[id];
        (mobj.momx, mobj.momy, mobj.momz) = (0, 0, 0);
        let info = &self.defs.mobjinfo[mobj.kind];
        let (deathstate, deathsound) = (info.deathstate, info.deathsound);
        self.set_mobj_state(id, deathstate)?;
        let sooner = self.random.p_random() & 3;
        if let Some(mobj) = self.thinkers.mobj_mut(id) {
            mobj.tics = mobj.tics.wrapping_sub(sooner).max(1);
            mobj.flags &= !MF_MISSILE;
        }
        if deathsound != 0 {
            self.start_sound(SoundOrigin::Thing(id), deathsound);
        }
        Ok(())
    }

    /// `P_CheckMissileSpawn`: a new missile moves ahead a little, so that it
    /// has a direction if it explodes at once.
    fn check_missile_spawn(&mut self, id: ThinkerId) -> Result<(), Stop> {
        let sooner = self.random.p_random() & 3;
        let th = &mut self.thinkers[id];
        th.tics = th.tics.wrapping_sub(sooner).max(1);
        th.x = th.x.wrapping_add(th.momx >> 1);
        th.y = th.y.wrapping_add(th.momy >> 1);
        th.z = th.z.wrapping_add(th.momz >> 1);
        let (x, y) = (th.x, th.y);
        if !self.try_move(id, x, y)? {
            self.explode_missile(id)?;
        }
        Ok(())
    }

    /// `P_SpawnMissile`: `source` sends a missile to `dest`, or to the middle
    /// of the map without one (`P_SubstNullMobj`).
    pub(crate) fn spawn_missile(
        &mut self,
        source: ThinkerId,
        dest: Option<ThinkerId>,
        kind: usize,
    ) -> Result<ThinkerId, Stop> {
        let s = &self.thinkers[source];
        let (x, y, z) = (s.x, s.y, s.z);
        let dest = dest.map(|d| &self.thinkers[d]);
        let (to_x, to_y, to_z) = dest.map_or((0, 0, 0), |d| (d.x, d.y, d.z));
        let fuzzy = dest.is_some_and(|d| d.flags & MF_SHADOW != 0);
        let info = &self.defs.mobjinfo[kind];
        let (seesound, speed) = (info.seesound, info.speed);

        let id = self.spawn_mobj(x, y, z.wrapping_add(32 * FRACUNIT), kind);
        if seesound != 0 {
            self.start_sound(SoundOrigin::Thing(id), seesound);
        }
        let mut angle = point_to_angle2(x, y, to_x, to_y);
        if fuzzy {
            angle = angle.wrapping_add((self.random.p_sub_random() << 20) as u32);
        }
        let fine = (angle >> ANGLETOFINESHIFT) as usize;
        let distance = approx_distance(to_x.wrapping_sub(x), to_y.wrapping_sub(y));
        let tics = distance.wrapping_div(speed).max(1);

        let th = &mut self.thinkers[id];
        th.target = Some(source);
        th.angle = angle;
        th.momx = fixed::mul(speed, finecosine(fine));
        th.momy = fixed::mul(speed, FINESINE[fine]);
        th.momz = to_z.wrapping_sub(z).wrapping_div(tics);
        self.check_missile_spawn(id)?;
        Ok(id)
    }

    /// `P_SpawnPlayerMissile`: the player fires a missile, at a monster if one
    /// is close to that direction.
    pub(crate) fn spawn_player_missile(&mut self, kind: usize) -> Result<(), Stop> {
        let source = self.player_mo();
        let (angle, target) = self.aim_near(source)?;
        let slope = target.map_or(0, |(_, slope)| slope);
        let s = &self.thinkers[source];
        let angle = if target.is_some() { angle } else { s.angle };
        let (x, y, z) = (s.x, s.y, s.z.wrapping_add(32 * FRACUNIT));
        let info = &self.defs.mobjinfo[kind];
        let (seesound, speed) = (info.seesound, info.speed);

        let id = self.spawn_mobj(x, y, z, kind);
        if seesound != 0 {
            self.start_sound(SoundOrigin::Thing(id), seesound);
        }
        let fine = (angle >> ANGLETOFINESHIFT) as usize;
        let th = &mut self.thinkers[id];
        th.target = Some(source);
        th.angle = angle;
        th.momx = fixed::mul(speed, finecosine(fine));
        th.momy = fixed::mul(speed, FINESINE[fine]);
        th.momz = fixed::mul(speed, slope);
        self.check_missile_spawn(id)
    }

    /// Aims straight ahead, then a little to the left and to the right. The
    /// last direction, and what is there.
    pub(crate) fn aim_near(
        &mut self,
        mo: ThinkerId,
    ) -> Result<(Angle, Option<(ThinkerId, Fixed)>), Stop> {
        let ahead = self.thinkers[mo].angle;
        let mut angle = ahead;
        let mut target = None;
        for turn in [0, 1 << 26, (1_u32 << 26).wrapping_neg()] {
            angle = ahead.wrapping_add(turn);
            target = self.aim_line_attack(Some(mo), angle, 16 * 64 * FRACUNIT)?;
            if target.is_some() {
                break;
            }
        }
        Ok((angle, target))
    }

    /// The start of `P_SpawnPuff` and `P_SpawnBlood`.
    fn spawn_splash(
        &mut self,
        (x, y, z): (Fixed, Fixed, Fixed),
        kind: usize,
        momz: Fixed,
    ) -> ThinkerId {
        let z = z.wrapping_add(self.random.p_sub_random() << 10);
        let id = self.spawn_mobj(x, y, z, kind);
        let sooner = self.random.p_random() & 3;
        let th = &mut self.thinkers[id];
        th.momz = momz;
        th.tics = th.tics.wrapping_sub(sooner).max(1);
        id
    }

    /// `P_SpawnPuff`: where something was hit.
    pub(crate) fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) -> Result<(), Stop> {
        let id = self.spawn_splash((x, y, z), MT_PUFF, FRACUNIT);
        // A fist makes no sparks. The chainsaw reaches a little further.
        if self.attackrange == MELEERANGE {
            self.set_mobj_state(id, S_PUFF3)?;
        }
        Ok(())
    }

    /// `P_SpawnBlood`: less of it for less damage.
    pub(crate) fn spawn_blood(
        &mut self,
        x: Fixed,
        y: Fixed,
        z: Fixed,
        damage: i32,
    ) -> Result<(), Stop> {
        let id = self.spawn_splash((x, y, z), MT_BLOOD, 2 * FRACUNIT);
        match damage {
            13.. => {}
            9..=12 => _ = self.set_mobj_state(id, S_BLOOD2)?,
            _ => _ = self.set_mobj_state(id, S_BLOOD3)?,
        }
        Ok(())
    }

    /// `P_XYMovement`
    fn xy_movement(&mut self, id: ThinkerId) -> Result<(), Stop> {
        let mobj = &mut self.thinkers[id];
        if mobj.momx == 0 && mobj.momy == 0 {
            if mobj.flags & MF_SKULLFLY != 0 {
                // The skull slammed into something.
                mobj.flags &= !MF_SKULLFLY;
                mobj.momz = 0;
                let spawnstate = self.defs.mobjinfo[mobj.kind].spawnstate;
                self.set_mobj_state(id, spawnstate)?;
            }
            return Ok(());
        }
        mobj.momx = mobj.momx.clamp(-MAXMOVE, MAXMOVE);
        mobj.momy = mobj.momy.clamp(-MAXMOVE, MAXMOVE);
        let is_player = mobj.player.is_some();

        let (mut xmove, mut ymove) = (mobj.momx, mobj.momy);
        while xmove != 0 || ymove != 0 {
            let mobj = &self.thinkers[id];
            let (x, y);
            // Only fast moves up or to the right are made in two steps.
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                x = mobj.x.wrapping_add(xmove / 2);
                y = mobj.y.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                x = mobj.x.wrapping_add(xmove);
                y = mobj.y.wrapping_add(ymove);
                (xmove, ymove) = (0, 0);
            }
            if self.try_move(id, x, y)? {
                continue;
            }
            let mobj = &mut self.thinkers[id];
            if is_player {
                self.slide_move(id)?;
            } else if mobj.flags & MF_MISSILE != 0 {
                // It does not explode at the sky, but is gone.
                let behind = self.ceilingline.and_then(|l| self.level.lines[l].backsector);
                let sky = |s: usize| i32::from(self.level.sectors[s].ceilingpic) == self.sky_flat;
                if behind.is_some_and(sky) {
                    self.remove_mobj(id);
                    return Ok(());
                }
                self.explode_missile(id)?;
            } else {
                (mobj.momx, mobj.momy) = (0, 0);
            }
        }

        let mobj = &mut self.thinkers[id];
        if is_player && self.players[self.who].cheats & CF_NOMOMENTUM != 0 {
            (mobj.momx, mobj.momy) = (0, 0);
            return Ok(());
        }
        // No friction for missiles, nor in the air.
        if mobj.flags & (MF_MISSILE | MF_SKULLFLY) != 0 || mobj.z > mobj.floorz {
            return Ok(());
        }
        let speeds = [mobj.momx, mobj.momy];
        let slower_than = |limit: Fixed| speeds.iter().all(|&s| -limit < s && s < limit);
        if mobj.flags & MF_CORPSE != 0 && !slower_than(FRACUNIT / 4 + 1) {
            // It slides on while it is halfway off a step.
            let sector = self.level.subsectors[mobj.subsector].sector;
            if mobj.floorz != self.level.sectors[sector].floorheight {
                return Ok(());
            }
        }

        let cmd = self.players[self.who].cmd;
        let pushed = is_player && (cmd.forwardmove != 0 || cmd.sidemove != 0);
        if slower_than(STOPSPEED) && !pushed {
            (mobj.momx, mobj.momy) = (0, 0);
            // The player stops walking.
            let mo = self.player_mo();
            let walks = S_PLAY_RUN1..S_PLAY_RUN1 + 4;
            if is_player && walks.contains(&self.thinkers[mo].state) {
                self.set_mobj_state(mo, S_PLAY)?;
            }
        } else {
            mobj.momx = fixed::mul(mobj.momx, FRICTION);
            mobj.momy = fixed::mul(mobj.momy, FRICTION);
        }
        Ok(())
    }

    /// `P_ZMovement`
    fn z_movement(&mut self, id: ThinkerId) -> Result<(), Stop> {
        let target = self.thinkers[id].target.map(|t| &self.thinkers[t]);
        let target = target.map(|t| (t.x, t.y, t.z));
        let mobj = &mut self.thinkers[id];
        let player = &mut self.players[self.who];
        if mobj.player.is_some() && mobj.z < mobj.floorz {
            // A step up is smooth for the eyes.
            let step = mobj.floorz.wrapping_sub(mobj.z);
            player.viewheight = player.viewheight.wrapping_sub(step);
            player.deltaviewheight = VIEWHEIGHT.wrapping_sub(player.viewheight) >> 3;
        }
        mobj.z = mobj.z.wrapping_add(mobj.momz);

        if let Some((x, y, z)) = target.filter(|_| mobj.flags & MF_FLOAT != 0) {
            // Float to the height of the target if it is close.
            if mobj.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
                let dist = approx_distance(mobj.x.wrapping_sub(x), mobj.y.wrapping_sub(y));
                let delta = z.wrapping_add(mobj.height >> 1).wrapping_sub(mobj.z);
                if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                    mobj.z = mobj.z.wrapping_sub(FLOATSPEED);
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    mobj.z = mobj.z.wrapping_add(FLOATSPEED);
                }
            }
        }

        let mut oof = false;
        let mut explodes = false;
        let missile = mobj.flags & (MF_MISSILE | MF_NOCLIP) == MF_MISSILE;
        let skull = mobj.flags & MF_SKULLFLY != 0;
        if mobj.z <= mobj.floorz {
            // The Ultimate DOOM lets a skull bounce before its speed is lost;
            // the others turn nothing around.
            let bounces = self.mode == GameMode::Retail;
            if bounces && skull {
                mobj.momz = mobj.momz.wrapping_neg();
            }
            if mobj.momz < 0 {
                if mobj.player.is_some() && mobj.momz < -GRAVITY * 8 {
                    // The knees bend.
                    player.deltaviewheight = mobj.momz >> 3;
                    oof = true;
                }
                mobj.momz = 0;
            }
            mobj.z = mobj.floorz;
            // A skull that a floor hits from below.
            if !bounces && skull {
                mobj.momz = mobj.momz.wrapping_neg();
            }
            explodes = missile;
        } else if mobj.flags & MF_NOGRAVITY == 0 {
            mobj.momz = if mobj.momz == 0 {
                -GRAVITY * 2
            } else {
                mobj.momz.wrapping_sub(GRAVITY)
            };
        }

        if !explodes && mobj.z.wrapping_add(mobj.height) > mobj.ceilingz {
            mobj.momz = mobj.momz.min(0);
            mobj.z = mobj.ceilingz.wrapping_sub(mobj.height);
            if skull {
                mobj.momz = mobj.momz.wrapping_neg();
            }
            explodes = missile;
        }
        if oof {
            self.start_sound(SoundOrigin::Thing(id), SFX_OOF);
        }
        if explodes {
            self.explode_missile(id)?;
        }
        Ok(())
    }

    /// `P_NightmareRespawn`: a dead monster comes back where it started.
    fn nightmare_respawn(&mut self, id: ThinkerId) -> Result<(), Stop> {
        let old = &self.thinkers[id];
        let (kind, start, old_x, old_y) = (old.kind, old.spawnpoint, old.x, old.y);
        let old_sector = self.level.subsectors[old.subsector].sector;
        let (x, y) = position(start);
        // Something is in the way.
        if !self.check_position(id, x, y)? {
            return Ok(());
        }
        let new_sector = self.level.subsectors[self.level.point_in_subsector(x, y)].sector;
        for (x, y, sector) in [(old_x, old_y, old_sector), (x, y, new_sector)] {
            let z = self.level.sectors[sector].floorheight;
            let fog = self.spawn_mobj(x, y, z, MT_TFOG);
            self.start_sound(SoundOrigin::Thing(fog), SFX_TELEPT);
        }
        let z = if self.defs.mobjinfo[kind].flags & MF_SPAWNCEILING != 0 {
            ONCEILINGZ
        } else {
            ONFLOORZ
        };
        let new = self.spawn_mobj(x, y, z, kind);
        let mobj = &mut self.thinkers[new];
        mobj.spawnpoint = start;
        mobj.angle = angle(start);
        if start.options & MTF_AMBUSH != 0 {
            mobj.flags |= MF_AMBUSH;
        }
        mobj.reactiontime = 18;
        self.remove_mobj(id);
        Ok(())
    }

    /// `P_MobjThinker`
    pub(crate) fn mobj_think(&mut self, id: ThinkerId) -> Result<(), Stop> {
        let who = self.thinkers[id].player.unwrap_or(self.who);
        self.as_player(who, |game| game.move_mobj(id))
    }

    fn move_mobj(&mut self, id: ThinkerId) -> Result<(), Stop> {
        let mobj = &self.thinkers[id];
        if mobj.momx != 0 || mobj.momy != 0 || mobj.flags & MF_SKULLFLY != 0 {
            self.xy_movement(id)?;
        }
        let Some(mobj) = self.thinkers.mobj(id) else {
            return Ok(());
        };
        if mobj.z != mobj.floorz || mobj.momz != 0 {
            self.z_movement(id)?;
        }
        let Some(mobj) = self.thinkers.mobj_mut(id) else {
            return Ok(());
        };

        if mobj.tics != -1 {
            mobj.tics = mobj.tics.wrapping_sub(1);
            if mobj.tics == 0 {
                let next = self.defs.states[mobj.state as usize].nextstate;
                self.set_mobj_state(id, next)?;
            }
            return Ok(());
        }

        // A dead monster in nightmare.
        if mobj.flags & MF_COUNTKILL == 0 || !self.respawn_monsters {
            return Ok(());
        }
        mobj.movecount = mobj.movecount.wrapping_add(1);
        if mobj.movecount < 12 * TICRATE || self.leveltime & 31 != 0 || self.random.p_random() > 4 {
            return Ok(());
        }
        self.nightmare_respawn(id)
    }

    /// `P_RemoveMobj`. Things come back in deathmatch only, so they are not
    /// remembered.
    pub(crate) fn remove_mobj(&mut self, id: ThinkerId) {
        self.unset_thing_position(id);
        self.stop_sound(SoundOrigin::Thing(id));
        self.thinkers.remove(id);
    }

    /// `P_SpawnMobj`
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, kind: usize) -> ThinkerId {
        let info = &self.defs.mobjinfo[kind];
        let state = &self.defs.states[info.spawnstate as usize];
        let subsector = self.level.point_in_subsector(x, y);
        let sector = &self.level.sectors[self.level.subsectors[subsector].sector];
        let (floorz, ceilingz) = (sector.floorheight, sector.ceilingheight);
        let mobj = Mobj {
            x,
            y,
            z: match z {
                ONFLOORZ => floorz,
                ONCEILINGZ => ceilingz.wrapping_sub(info.height),
                z => z,
            },
            sprite: state.sprite,
            frame: state.frame,
            floorz,
            ceilingz,
            radius: info.radius,
            height: info.height,
            kind,
            tics: state.tics,
            state: info.spawnstate,
            flags: info.flags,
            health: info.spawnhealth,
            reactiontime: if self.skill == SK_NIGHTMARE {
                0
            } else {
                info.reactiontime
            },
            lastlook: self.random.p_random() % MAXPLAYERS as i32,
            ..Mobj::default()
        };
        let id = self.thinkers.add(Thinker::Mobj(Box::new(mobj)));
        self.set_thing_position(id);
        id
    }

    /// `P_SpawnMapThing`. An unknown kind is a fatal error.
    pub fn spawn_map_thing(&mut self, thing: MapThing) -> Result<(), Stop> {
        match thing.kind {
            // Nothing, the players, and starts for deathmatch.
            ..=0 | 11 => return Ok(()),
            1..=4 => {
                let who = thing.kind as usize - 1;
                self.starts[who] = thing;
                return self.spawn_player(who, thing);
            }
            _ => {}
        }
        if thing.options & MTF_MULTIPLAYER != 0 && !self.netgame {
            return Ok(());
        }
        let skill_bit = match self.skill {
            SK_BABY => 1,
            SK_NIGHTMARE => 4,
            // As doom.exe did, the shift count is taken modulo 32.
            skill => 1_i32.wrapping_shl(skill.wrapping_sub(1) as u32),
        };
        if i32::from(thing.options) & skill_bit == 0 {
            return Ok(());
        }
        let kind = self
            .defs
            .mobjinfo
            .iter()
            .position(|m| m.doomednum == i32::from(thing.kind))
            .ok_or_else(|| format!("P_SpawnMapThing: Unknown type {}", thing.kind))?;
        let flags = self.defs.mobjinfo[kind].flags;
        if self.nomonsters && (kind == MT_SKULL || flags & MF_COUNTKILL != 0) {
            return Ok(());
        }
        let z = if flags & MF_SPAWNCEILING != 0 {
            ONCEILINGZ
        } else {
            ONFLOORZ
        };
        let (x, y) = position(thing);
        let id = self.spawn_mobj(x, y, z, kind);
        self.total_kills += i32::from(flags & MF_COUNTKILL != 0);
        self.total_items += i32::from(flags & MF_COUNTITEM != 0);

        let tics = self.defs.states[self.defs.mobjinfo[kind].spawnstate as usize].tics;
        let first_tics = if tics > 0 {
            1 + self.random.p_random() % tics
        } else {
            tics
        };
        if let Some(mobj) = self.thinkers.mobj_mut(id) {
            mobj.spawnpoint = thing;
            mobj.tics = first_tics;
            mobj.angle = angle(thing);
            if thing.options & MTF_AMBUSH != 0 {
                mobj.flags |= MF_AMBUSH;
            }
        }
        Ok(())
    }

    /// `P_SpawnPlayer`: a player starts here, if one with this number plays.
    pub(crate) fn spawn_player(&mut self, who: usize, start: MapThing) -> Result<(), Stop> {
        if !self.in_game[who] {
            return Ok(());
        }
        if self.players[who].state == PlayerState::Reborn {
            self.players[who].reborn(&self.defs);
        }
        let (x, y) = position(start);
        let id = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        let player = &mut self.players[who];
        let mobj = &mut self.thinkers[id];
        // Each has another colour.
        mobj.flags |= (who as i32) << MF_TRANSSHIFT;
        mobj.angle = angle(start);
        mobj.player = Some(who);
        mobj.health = player.health;
        player.mo = Some(id);
        player.state = PlayerState::Live;
        player.refire = 0;
        player.message = None;
        player.damagecount = 0;
        player.bonuscount = 0;
        player.extralight = 0;
        player.fixedcolormap = 0;
        player.viewheight = VIEWHEIGHT;
        self.as_player(who, Game::setup_psprites)?;
        if who == self.console {
            self.shown = who;
            self.start_status();
            self.start_messages();
        }
        Ok(())
    }

    /// `G_DoReborn`: alone, the player starts the level from scratch. One of
    /// more comes back at a start where nobody stands.
    pub(crate) fn come_back(&mut self, who: usize) -> Result<(), Stop> {
        if !self.netgame {
            self.action = GameAction::LoadLevel;
            return Ok(());
        }
        let body = self.players[who].mo.ok_or_else(|| "G_DoReborn: a player without a thing".to_string())?;
        self.thinkers[body].player = None;
        // The player's own start, the others, and the own one in any case.
        for start in [who, 0, 1, 2, 3] {
            if self.is_free_start(who, body, self.starts[start])? {
                return self.spawn_player(who, self.starts[start]);
            }
        }
        self.spawn_player(who, self.starts[who])
    }

    /// `G_CheckSpot`: whether the player could start here. If so, there is fog,
    /// and the body stays, but not for ever.
    fn is_free_start(
        &mut self,
        who: usize,
        body: ThinkerId,
        start: MapThing,
    ) -> Result<bool, Stop> {
        let (x, y) = position(start);
        if !self.as_player(who, |game| game.check_position(body, x, y))? {
            return Ok(false);
        }
        let slot = self.body_slot % BODYQUESIZE;
        if self.body_slot >= BODYQUESIZE {
            if let Some(old) = self.bodies[slot] {
                self.remove_mobj(old);
            }
        }
        self.bodies[slot] = Some(body);
        self.body_slot += 1;

        let sector = self.level.subsectors[self.level.point_in_subsector(x, y)].sector;
        let z = self.level.sectors[sector].floorheight;
        let (dx, dy) = fog_direction(start.angle)?;
        let fog = self.spawn_mobj(
            x.wrapping_add(dx.wrapping_mul(20)),
            y.wrapping_add(dy.wrapping_mul(20)),
            z,
            MT_TFOG,
        );
        if self.players[self.console].viewz != 1 {
            self.start_sound(SoundOrigin::Thing(fog), SFX_TELEPT);
        }
        Ok(true)
    }

    /// `P_SetThingPosition`: links a thing to the sector and the block it is
    /// in, by its x and y.
    pub fn set_thing_position(&mut self, id: ThinkerId) {
        let Some(mobj) = self.thinkers.mobj_mut(id) else {
            return;
        };
        let subsector = self.level.point_in_subsector(mobj.x, mobj.y);
        mobj.subsector = subsector;
        let (flags, x, y) = (mobj.flags, mobj.x, mobj.y);

        if flags & MF_NOSECTOR == 0 {
            let sector = self.level.subsectors[subsector].sector;
            let next = self.level.sectors[sector].thinglist.replace(id);
            mobj.sprev = None;
            mobj.snext = next;
            if let Some(next) = next.and_then(|n| self.thinkers.mobj_mut(n)) {
                next.sprev = Some(id);
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let map = &mut self.level.blockmap;
            // Off the map there is no list.
            let next = map.block_at(x, y).and_then(|b| map.links.get_mut(b)?.replace(id));
            if let Some(mobj) = self.thinkers.mobj_mut(id) {
                mobj.bprev = None;
                mobj.bnext = next;
            }
            if let Some(next) = next.and_then(|n| self.thinkers.mobj_mut(n)) {
                next.bprev = Some(id);
            }
        }
    }

    /// `P_UnsetThingPosition`: undoes `set_thing_position`, before a thing
    /// moves or goes. The thing keeps its own links, like the original's.
    pub fn unset_thing_position(&mut self, id: ThinkerId) {
        let Some(mobj) = self.thinkers.mobj(id) else {
            return;
        };
        let (flags, x, y, subsector) = (mobj.flags, mobj.x, mobj.y, mobj.subsector);
        let (snext, sprev, bnext, bprev) = (mobj.snext, mobj.sprev, mobj.bnext, mobj.bprev);

        if flags & MF_NOSECTOR == 0 {
            if let Some(next) = snext.and_then(|n| self.thinkers.mobj_mut(n)) {
                next.sprev = sprev;
            }
            match sprev {
                Some(prev) => {
                    if let Some(prev) = self.thinkers.mobj_mut(prev) {
                        prev.snext = snext;
                    }
                }
                None => {
                    let sector = self.level.subsectors[subsector].sector;
                    self.level.sectors[sector].thinglist = snext;
                }
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if let Some(next) = bnext.and_then(|n| self.thinkers.mobj_mut(n)) {
                next.bprev = bprev;
            }
            match bprev {
                Some(prev) => {
                    if let Some(prev) = self.thinkers.mobj_mut(prev) {
                        prev.bnext = bnext;
                    }
                }
                None => {
                    let map = &mut self.level.blockmap;
                    let block = map.block_at(x, y);
                    if let Some(first) = block.and_then(|b| map.links.get_mut(b)) {
                        *first = bnext;
                    }
                }
            }
        }
    }
}

/// Where the fog is before a player who comes back. doom.exe read before the
/// start of its table for four of the eight directions, and found tangents.
fn fog_direction(degrees: i16) -> Result<(Fixed, Fixed), String> {
    let eighth = i32::from(degrees) / 45;
    Ok(match eighth {
        0..=3 => {
            let fine = (eighth * 1024) as usize;
            (finecosine(fine), FINESINE[fine])
        }
        4 => (FINETANGENT[2048], FINETANGENT[0]),
        5 => (FINETANGENT[3072], FINETANGENT[1024]),
        6 => (FINESINE[0], FINETANGENT[2048]),
        7 => (FINESINE[1024], FINETANGENT[3072]),
        _ => return Err(format!("G_CheckSpot: unexpected angle {}", eighth * 1024)),
    })
}

fn position(thing: MapThing) -> (Fixed, Fixed) {
    (
        Fixed::from(thing.x) << FRACBITS,
        Fixed::from(thing.y) << FRACBITS,
    )
}

/// The angle of a thing, rounded to one of eight directions.
fn angle(thing: MapThing) -> Angle {
    ANG45.wrapping_mul(i32::from(thing.angle / 45) as Angle)
}
