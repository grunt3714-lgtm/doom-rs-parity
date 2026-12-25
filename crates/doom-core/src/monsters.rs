//! What monsters do to their target, and how they suffer and die
//! (`p_enemy.c`).

use crate::{
    attack::MISSILERANGE,
    enemy::DI_NODIR,
    fixed::{self, approx_distance, Fixed, FRACUNIT},
    game::{Game, GameMode},
    info::*,
    level::{MAPBLOCKSHIFT, MAXRADIUS},
    sounds::*,
    stop::Stop,
    tables::{
        finecosine, point_to_angle2, Angle, ANG180, ANG270, ANG90, ANGLETOFINESHIFT, FINESINE,
    },
    thinker::ThinkerId,
    unported::SoundOrigin,
};

/// `TRACEANGLE`: how fast a revenant's missile turns.
const TRACEANGLE: Angle = 0xc00_0000;

/// `FATSPREAD`: the angle between the missiles of a mancubus.
const FATSPREAD: Angle = ANG90 / 8;

const SKULLSPEED: Fixed = 20 * FRACUNIT;

/// `length` in this direction.
fn vector(angle: Angle, length: Fixed) -> (Fixed, Fixed) {
    let fine = (angle >> ANGLETOFINESHIFT) as usize;
    (fixed::mul(length, finecosine(fine)), fixed::mul(length, FINESINE[fine]))
}

impl Game {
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

    /// `A_Explode`: a rocket or a barrel. `target` is who fired it or who hit
    /// it before.
    pub(crate) fn explode(&mut self, thing: ThinkerId) -> Result<(), Stop> {
        self.radius_attack(thing, self.thinkers[thing].target, 128)
    }

    fn sound_of(&mut self, actor: ThinkerId, sound: i32) {
        self.start_sound(SoundOrigin::Thing(actor), sound);
    }

    /// Hurts the target with a random part of `most` steps of damage.
    fn strike(&mut self, actor: ThinkerId, most: i32, step: i32) -> Result<(), Stop> {
        let damage = (self.random.p_random() % most + 1) * step;
        match self.thinkers[actor].target {
            Some(target) => self.damage_mobj(target, Some(actor), Some(actor), damage),
            None => Ok(()),
        }
    }

    /// Bullets at the target, each a little off.
    fn shoot_bullets(&mut self, actor: ThinkerId, count: usize) -> Result<(), Stop> {
        self.face_target(actor)?;
        let angle = self.thinkers[actor].angle;
        let aim = self.aim_line_attack(Some(actor), angle, MISSILERANGE)?;
        let slope = aim.map_or(0, |(_, slope)| slope);
        for _ in 0..count {
            let angle = angle.wrapping_add((self.random.p_sub_random() << 20) as Angle);
            let damage = (self.random.p_random() % 5 + 1) * 3;
            self.line_attack(actor, angle, MISSILERANGE, slope, damage)?;
        }
        Ok(())
    }

    /// `A_PosAttack`, `A_SPosAttack` and `A_CPosAttack`
    pub(crate) fn gun_attack(
        &mut self,
        actor: ThinkerId,
        sound: i32,
        bullets: usize,
    ) -> Result<(), Stop> {
        if self.thinkers[actor].target.is_none() {
            return Ok(());
        }
        self.sound_of(actor, sound);
        self.shoot_bullets(actor, bullets)
    }

    /// `A_CPosRefire` and `A_SpidRefire`: goes on until the target is dead or
    /// out of sight, and now and then even so.
    pub(crate) fn refire_gun(&mut self, actor: ThinkerId, luck: i32) -> Result<(), Stop> {
        self.face_target(actor)?;
        if self.random.p_random() < luck {
            return Ok(());
        }
        let target = self.thinkers[actor].target;
        let target = target.filter(|&t| self.thinkers[t].health > 0);
        if !target.is_some_and(|t| self.check_sight(actor, t)) {
            let seestate = self.defs.mobjinfo[self.thinkers[actor].kind].seestate;
            self.set_mobj_state(actor, seestate)?;
        }
        Ok(())
    }

    /// `A_BspiAttack` and `A_CyberAttack`: a missile from any distance.
    pub(crate) fn missile_attack(&mut self, actor: ThinkerId, kind: usize) -> Result<(), Stop> {
        let target = self.thinkers[actor].target;
        if target.is_some() {
            self.face_target(actor)?;
            self.spawn_missile(actor, target, kind)?;
        }
        Ok(())
    }

    /// `A_TroopAttack`
    pub(crate) fn troop_attack(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        self.face_target(actor)?;
        self.claw_or_missile(actor, 3, MT_TROOPSHOT)
    }

    /// `A_BruisAttack`: it does not turn to the target.
    pub(crate) fn bruis_attack(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        self.claw_or_missile(actor, 10, MT_BRUISERSHOT)
    }

    fn claw_or_missile(&mut self, actor: ThinkerId, step: i32, kind: usize) -> Result<(), Stop> {
        let target = self.thinkers[actor].target;
        if target.is_none() {
            return Ok(());
        }
        if self.in_melee_range(actor) {
            self.sound_of(actor, SFX_CLAW);
            return self.strike(actor, 8, step);
        }
        self.spawn_missile(actor, target, kind)?;
        Ok(())
    }

    /// `A_SargAttack`
    pub(crate) fn sarg_attack(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        self.face_target(actor)?;
        if self.in_melee_range(actor) {
            self.strike(actor, 10, 4)?;
        }
        Ok(())
    }

    /// `A_HeadAttack`
    pub(crate) fn head_attack(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let target = self.thinkers[actor].target;
        if target.is_none() {
            return Ok(());
        }
        self.face_target(actor)?;
        if self.in_melee_range(actor) {
            return self.strike(actor, 6, 10);
        }
        self.spawn_missile(actor, target, MT_HEADSHOT)?;
        Ok(())
    }

    /// `A_SkelMissile`: it starts higher than others, and follows the target.
    pub(crate) fn skel_missile(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let target = self.thinkers[actor].target;
        if target.is_none() {
            return Ok(());
        }
        self.face_target(actor)?;
        let a = &mut self.thinkers[actor];
        a.z = a.z.wrapping_add(16 * FRACUNIT);
        let missile = self.spawn_missile(actor, target, MT_TRACER)?;
        let a = &mut self.thinkers[actor];
        a.z = a.z.wrapping_sub(16 * FRACUNIT);

        let mo = &mut self.thinkers[missile];
        mo.x = mo.x.wrapping_add(mo.momx);
        mo.y = mo.y.wrapping_add(mo.momy);
        mo.tracer = target;
        Ok(())
    }

    /// `A_Tracer`: such a missile leaves smoke behind, and turns to its target.
    /// It does so in every fourth tic of the program, not of the level.
    pub(crate) fn tracer(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        if self.gametic & 3 != 0 {
            return Ok(());
        }
        let a = &self.thinkers[actor];
        let (x, y, z) = (a.x, a.y, a.z);
        let (momx, momy) = (a.momx, a.momy);
        self.spawn_puff(x, y, z)?;
        let smoke = self.spawn_mobj(x.wrapping_sub(momx), y.wrapping_sub(momy), z, MT_SMOKE);
        let sooner = self.random.p_random() & 3;
        let th = &mut self.thinkers[smoke];
        th.momz = FRACUNIT;
        th.tics = th.tics.wrapping_sub(sooner).max(1);

        let dest = self.thinkers[actor].tracer.map(|t| &self.thinkers[t]);
        let Some(dest) = dest.filter(|d| d.health > 0) else {
            return Ok(());
        };
        let (to_x, to_y, to_z) = (dest.x, dest.y, dest.z);
        let a = &mut self.thinkers[actor];
        let speed = self.defs.mobjinfo[a.kind].speed;
        let exact = point_to_angle2(a.x, a.y, to_x, to_y);
        if exact != a.angle {
            // Not past the target.
            if exact.wrapping_sub(a.angle) > ANG180 {
                a.angle = a.angle.wrapping_sub(TRACEANGLE);
                if exact.wrapping_sub(a.angle) < ANG180 {
                    a.angle = exact;
                }
            } else {
                a.angle = a.angle.wrapping_add(TRACEANGLE);
                if exact.wrapping_sub(a.angle) > ANG180 {
                    a.angle = exact;
                }
            }
        }
        (a.momx, a.momy) = vector(a.angle, speed);

        // Up or down, to a point above its feet.
        let dist = approx_distance(to_x.wrapping_sub(a.x), to_y.wrapping_sub(a.y));
        let tics = dist.wrapping_div(speed).max(1);
        let rise = to_z.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z);
        let change = if rise / tics < a.momz { -FRACUNIT / 8 } else { FRACUNIT / 8 };
        a.momz = a.momz.wrapping_add(change);
        Ok(())
    }

    /// `A_SkelWhoosh`
    pub(crate) fn skel_whoosh(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        if self.thinkers[actor].target.is_some() {
            self.face_target(actor)?;
            self.sound_of(actor, SFX_SKESWG);
        }
        Ok(())
    }

    /// `A_SkelFist`
    pub(crate) fn skel_fist(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        self.face_target(actor)?;
        if self.in_melee_range(actor) {
            self.sound_of(actor, SFX_SKEPCH);
            self.strike(actor, 10, 6)?;
        }
        Ok(())
    }

    /// `PIT_VileCheck`: whether an arch-vile that gets to `x`, `y` can raise
    /// this body: it lies there, and has room to stand.
    fn can_be_raised(&mut self, thing: ThinkerId, x: Fixed, y: Fixed) -> Result<bool, Stop> {
        let th = &mut self.thinkers[thing];
        let info = &self.defs.mobjinfo[th.kind];
        let reach = info.radius.wrapping_add(self.defs.mobjinfo[MT_VILE].radius);
        if th.flags & MF_CORPSE == 0
            || th.tics != -1
            || info.raisestate == S_NULL
            || th.x.wrapping_sub(x).wrapping_abs() > reach
            || th.y.wrapping_sub(y).wrapping_abs() > reach
        {
            return Ok(false);
        }
        (th.momx, th.momy) = (0, 0);
        th.height <<= 2;
        let (x, y) = (th.x, th.y);
        let fits = self.check_position(thing, x, y)?;
        self.thinkers[thing].height >>= 2;
        Ok(fits)
    }

    /// `A_VileChase`: raises the dead on its way.
    pub(crate) fn vile_chase(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        if self.thinkers[actor].movedir == DI_NODIR {
            return self.chase(actor);
        }
        let (x, y) = self.place_ahead(actor);
        let map = &self.level.blockmap;
        let blocks = |at: Fixed, origin: Fixed| {
            let at = at.wrapping_sub(origin);
            let block = |at: Fixed| at >> MAPBLOCKSHIFT;
            block(at.wrapping_sub(MAXRADIUS * 2))..=block(at.wrapping_add(MAXRADIUS * 2))
        };
        let (columns, rows) = (blocks(x, map.orgx), blocks(y, map.orgy));
        for (bx, by) in columns.flat_map(|x| rows.clone().map(move |y| (x, y))) {
            let mut body = None;
            self.each_thing_in_block(bx, by, |game, thing| {
                if game.can_be_raised(thing, x, y)? {
                    body = Some(thing);
                }
                Ok(body.is_none())
            })?;
            if let Some(body) = body {
                return self.raise_body(actor, body);
            }
        }
        self.chase(actor)
    }

    /// An arch-vile gives a body its life back.
    fn raise_body(&mut self, vile: ThinkerId, body: ThinkerId) -> Result<(), Stop> {
        let target = self.thinkers[vile].target.replace(body);
        self.face_target(vile)?;
        self.thinkers[vile].target = target;
        self.set_mobj_state(vile, S_VILE_HEAL1)?;
        self.sound_of(body, SFX_SLOP);

        let info = self.defs.mobjinfo[self.thinkers[body].kind];
        self.set_mobj_state(body, info.raisestate)?;
        let th = &mut self.thinkers[body];
        // A body that was crushed has no height, and gets none.
        th.height <<= 2;
        th.flags = info.flags;
        th.health = info.spawnhealth;
        th.target = None;
        Ok(())
    }

    /// `A_VileStart`
    pub(crate) fn vile_start(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        self.sound_of(actor, SFX_VILATK);
        Ok(())
    }

    /// `A_StartFire` and `A_FireCrackle`
    pub(crate) fn fire_with_sound(&mut self, actor: ThinkerId, sound: i32) -> Result<(), Stop> {
        self.sound_of(actor, sound);
        self.fire(actor)
    }

    /// `A_Fire`: the fire stays before the victim, as long as the arch-vile
    /// sees it.
    pub(crate) fn fire(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let a = &self.thinkers[actor];
        // Only an arch-vile sets a victim, and itself with it.
        let (Some(dest), Some(vile)) = (a.tracer, a.target) else {
            return Ok(());
        };
        if !self.check_sight(vile, dest) {
            return Ok(());
        }
        let d = &self.thinkers[dest];
        let (dx, dy) = vector(d.angle, 24 * FRACUNIT);
        let (x, y, z) = (d.x.wrapping_add(dx), d.y.wrapping_add(dy), d.z);
        self.unset_thing_position(actor);
        let a = &mut self.thinkers[actor];
        (a.x, a.y, a.z) = (x, y, z);
        self.set_thing_position(actor);
        Ok(())
    }

    /// `A_VileTarget`: lights the fire. A slip of the original starts it at
    /// the x of the target twice, but if the target is in sight it does not
    /// stay there.
    pub(crate) fn vile_target(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let Some(target) = self.thinkers[actor].target else {
            return Ok(());
        };
        self.face_target(actor)?;
        let t = &self.thinkers[target];
        let (x, z) = (t.x, t.z);
        let fog = self.spawn_mobj(x, x, z, MT_FIRE);
        self.thinkers[actor].tracer = Some(fog);
        let th = &mut self.thinkers[fog];
        th.target = Some(actor);
        th.tracer = Some(target);
        self.fire(fog)
    }

    /// `A_VileAttack`: throws the target up, and the fire explodes.
    pub(crate) fn vile_attack(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let Some(target) = self.thinkers[actor].target else {
            return Ok(());
        };
        self.face_target(actor)?;
        if !self.check_sight(actor, target) {
            return Ok(());
        }
        self.sound_of(actor, SFX_BAREXP);
        self.damage_mobj(target, Some(actor), Some(actor), 20)?;
        let t = &mut self.thinkers[target];
        t.momz = (1000 * FRACUNIT).wrapping_div(self.defs.mobjinfo[t.kind].mass);
        let (x, y) = (t.x, t.y);

        let a = &self.thinkers[actor];
        let Some(fire) = a.tracer else {
            return Ok(());
        };
        // Between the two. The fire may be out already.
        let (dx, dy) = vector(a.angle, 24 * FRACUNIT);
        let th = &mut self.thinkers[fire];
        (th.x, th.y) = (x.wrapping_sub(dx), y.wrapping_sub(dy));
        self.radius_attack(fire, Some(actor), 70)
    }

    /// `A_FatRaise`
    pub(crate) fn fat_raise(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        self.face_target(actor)?;
        self.sound_of(actor, SFX_MANATK);
        Ok(())
    }

    /// `A_FatAttack1`, `A_FatAttack2` and `A_FatAttack3`: turns by `turn`, and
    /// sends two missiles, turned by these angles.
    pub(crate) fn fat_attack(
        &mut self,
        actor: ThinkerId,
        turn: Angle,
        missiles: [Angle; 2],
    ) -> Result<(), Stop> {
        self.face_target(actor)?;
        let a = &mut self.thinkers[actor];
        a.angle = a.angle.wrapping_add(turn);
        let target = a.target;
        for turn in missiles {
            let missile = self.spawn_missile(actor, target, MT_FATSHOT)?;
            if turn == 0 {
                continue;
            }
            // One that has hit something already moves again.
            let mo = &mut self.thinkers[missile];
            mo.angle = mo.angle.wrapping_add(turn);
            (mo.momx, mo.momy) = vector(mo.angle, self.defs.mobjinfo[mo.kind].speed);
        }
        Ok(())
    }

    /// `A_SkullAttack`: flies at the target like a missile.
    pub(crate) fn skull_attack(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        let a = &mut self.thinkers[actor];
        let Some(target) = a.target else {
            return Ok(());
        };
        a.flags |= MF_SKULLFLY;
        let sound = self.defs.mobjinfo[a.kind].attacksound;
        self.sound_of(actor, sound);
        self.face_target(actor)?;
        let t = &self.thinkers[target];
        let (x, y, middle) = (t.x, t.y, t.z.wrapping_add(t.height >> 1));
        let a = &mut self.thinkers[actor];
        (a.momx, a.momy) = vector(a.angle, SKULLSPEED);
        let dist = approx_distance(x.wrapping_sub(a.x), y.wrapping_sub(a.y));
        a.momz = middle.wrapping_sub(a.z) / (dist / SKULLSPEED).max(1);
        Ok(())
    }

    /// `A_PainShootSkull`: spits out a skull, if there are not too many yet.
    fn shoot_skull(&mut self, actor: ThinkerId, angle: Angle) -> Result<(), Stop> {
        let skulls = self.thinkers.mobjs().filter(|m| m.kind == MT_SKULL).count();
        if skulls > 20 {
            return Ok(());
        }
        let a = &self.thinkers[actor];
        let radius = |kind: usize| self.defs.mobjinfo[kind].radius;
        let both = radius(a.kind).wrapping_add(radius(MT_SKULL));
        let (dx, dy) = vector(angle, (4 * FRACUNIT).wrapping_add(both.wrapping_mul(3) / 2));
        let (x, y) = (a.x.wrapping_add(dx), a.y.wrapping_add(dy));
        let (z, target) = (a.z.wrapping_add(8 * FRACUNIT), a.target);
        let skull = self.spawn_mobj(x, y, z, MT_SKULL);
        if !self.try_move(skull, x, y)? {
            // No room for it.
            return self.damage_mobj(skull, Some(actor), Some(actor), 10000);
        }
        self.thinkers[skull].target = target;
        self.skull_attack(skull)
    }

    /// `A_PainAttack`
    pub(crate) fn pain_attack(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        if self.thinkers[actor].target.is_none() {
            return Ok(());
        }
        self.face_target(actor)?;
        self.shoot_skull(actor, self.thinkers[actor].angle)
    }

    /// `A_PainDie`: three at once.
    pub(crate) fn pain_die(&mut self, actor: ThinkerId) -> Result<(), Stop> {
        self.fall(actor)?;
        for turn in [ANG90, ANG180, ANG270] {
            self.shoot_skull(actor, self.thinkers[actor].angle.wrapping_add(turn))?;
        }
        Ok(())
    }

    /// `A_Hoof`, `A_Metal` and `A_BabyMetal`: steps that are heard.
    pub(crate) fn loud_chase(&mut self, actor: ThinkerId, sound: i32) -> Result<(), Stop> {
        self.sound_of(actor, sound);
        self.chase(actor)
    }

    /// What a state does to its thing when it begins.
    pub(crate) fn mobj_action(&mut self, id: ThinkerId, action: Action) -> Result<(), Stop> {
        match action {
            Action::Look => self.look(id),
            Action::Chase => self.chase(id),
            Action::VileChase => self.vile_chase(id),
            Action::Hoof => self.loud_chase(id, SFX_HOOF),
            Action::Metal => self.loud_chase(id, SFX_METAL),
            Action::BabyMetal => self.loud_chase(id, SFX_BSPWLK),
            Action::FaceTarget => self.face_target(id),

            Action::PosAttack => self.gun_attack(id, SFX_PISTOL, 1),
            Action::SPosAttack => self.gun_attack(id, SFX_SHOTGN, 3),
            Action::CPosAttack => self.gun_attack(id, SFX_SHOTGN, 1),
            Action::CPosRefire => self.refire_gun(id, 40),
            Action::SpidRefire => self.refire_gun(id, 10),
            Action::BspiAttack => self.missile_attack(id, MT_ARACHPLAZ),
            Action::CyberAttack => self.missile_attack(id, MT_ROCKET),
            Action::TroopAttack => self.troop_attack(id),
            Action::BruisAttack => self.bruis_attack(id),
            Action::SargAttack => self.sarg_attack(id),
            Action::HeadAttack => self.head_attack(id),
            Action::SkelMissile => self.skel_missile(id),
            Action::Tracer => self.tracer(id),
            Action::SkelWhoosh => self.skel_whoosh(id),
            Action::SkelFist => self.skel_fist(id),
            Action::VileStart => self.vile_start(id),
            Action::VileTarget => self.vile_target(id),
            Action::VileAttack => self.vile_attack(id),
            Action::StartFire => self.fire_with_sound(id, SFX_FLAMST),
            Action::FireCrackle => self.fire_with_sound(id, SFX_FLAME),
            Action::Fire => self.fire(id),
            Action::FatRaise => self.fat_raise(id),
            Action::FatAttack1 => self.fat_attack(id, FATSPREAD, [0, FATSPREAD]),
            Action::FatAttack2 => {
                let right = FATSPREAD.wrapping_neg();
                self.fat_attack(id, right, [0, right.wrapping_mul(2)])
            }
            Action::FatAttack3 => {
                let left = FATSPREAD / 2;
                self.fat_attack(id, 0, [left.wrapping_neg(), left])
            }
            Action::SkullAttack => self.skull_attack(id),
            Action::PainAttack => self.pain_attack(id),

            Action::Pain => self.pain(id),
            Action::Scream => self.scream(id),
            Action::XScream => self.xscream(id),
            Action::PlayerScream => self.player_scream(id),
            Action::Fall => self.fall(id),
            Action::Explode => self.explode(id),
            Action::BFGSpray => self.bfg_spray(id),
            Action::PainDie => self.pain_die(id),
            Action::KeenDie => self.keen_die(id),
            Action::BossDeath => self.boss_death(id),

            Action::BrainAwake => self.brain_awake(),
            Action::BrainSpit => self.brain_spit(id),
            Action::BrainPain => self.brain_pain(),
            Action::BrainScream => self.brain_scream(id),
            Action::BrainExplode => self.brain_explode(id),
            Action::BrainDie => self.brain_die(),
            Action::SpawnSound => self.spawn_sound(id),
            Action::SpawnFly => self.spawn_fly(id),

            // What the player's weapon does. No thing has such a state.
            weapon => Stop::unported(&format!("A_{weapon:?} of a thing")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    /// Straight to the player, as `R_PointToAngle2` rounds it.
    const WEST: Angle = ANG180 - 1;

    /// The player at (64, 64), and a monster that is after it at (64 + `far`,
    /// 64), in a room with walls at 0 and 256.
    fn fight(kind: usize, far: i32) -> (Game, ThinkerId, ThinkerId) {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        let player = g.player_mo();
        let monster = g.spawn_mobj((64 + far) * FRACUNIT, 64 * FRACUNIT, 0, kind);
        g.thinkers[monster].target = Some(player);
        (g, player, monster)
    }

    fn count(g: &Game, kind: usize) -> usize {
        g.thinkers.mobjs().filter(|m| m.kind == kind).count()
    }

    #[test]
    fn an_imp_claws_what_is_near_and_throws_at_what_is_far() {
        let (mut g, player, imp) = fight(MT_TROOP, 50);
        g.troop_attack(imp).unwrap();
        assert_eq!((g.thinkers[imp].angle, count(&g, MT_TROOPSHOT)), (WEST, 0));
        assert!(g.thinkers[player].health < 100);

        let (mut g, player, imp) = fight(MT_TROOP, 150);
        g.troop_attack(imp).unwrap();
        assert_eq!((g.thinkers[player].health, count(&g, MT_TROOPSHOT)), (100, 1));
        assert!(g.thinkers.mobjs().last().unwrap().momx < 0);
    }

    #[test]
    fn a_mancubus_spreads_its_missiles() {
        let (mut g, _, fatso) = fight(MT_FATSO, 120);
        g.fat_attack(fatso, FATSPREAD, [0, FATSPREAD]).unwrap();
        let shots = g.thinkers.mobjs().filter(|m| m.kind == MT_FATSHOT);
        let angles: Vec<_> = shots.map(|m| m.angle).collect();
        // The first goes at the target, though the monster has turned.
        assert_eq!(angles, [WEST, WEST + FATSPREAD]);
        assert_eq!(g.thinkers[fatso].angle, WEST + FATSPREAD);
    }

    #[test]
    fn a_revenants_missile_turns_every_fourth_tic() {
        let (mut g, _, skel) = fight(MT_UNDEAD, 120);
        g.skel_missile(skel).unwrap();
        assert_eq!(g.thinkers[skel].z, 0);
        let missile = g.thinkers.iter().last().unwrap().0;
        g.thinkers[missile].angle = ANG90;
        g.gametic = 3;
        g.tracer(missile).unwrap();
        assert_eq!((g.thinkers[missile].angle, count(&g, MT_SMOKE)), (ANG90, 0));
        g.gametic = 4;
        // Its puff looks like that of a fist if the last attack was one.
        g.attackrange = crate::attack::MELEERANGE;
        g.tracer(missile).unwrap();
        assert_eq!((g.thinkers[missile].angle, count(&g, MT_SMOKE)), (ANG90 + TRACEANGLE, 1));
        let puff = g.thinkers.mobjs().find(|m| m.kind == MT_PUFF).unwrap();
        assert_eq!(puff.state, S_PUFF3);
    }

    #[test]
    fn an_arch_vile_raises_a_body_that_has_room() {
        let (mut g, player, vile) = fight(MT_VILE, 150);
        let imp = g.spawn_mobj(170 * FRACUNIT, 64 * FRACUNIT, 0, MT_TROOP);
        g.thinkers[vile].movedir = 4;
        g.damage_mobj(imp, None, Some(player), 61).unwrap();
        // It has to lie still first.
        g.vile_chase(vile).unwrap();
        assert!(g.thinkers[imp].health <= 0);
        let height = g.defs.mobjinfo[MT_TROOP].height;
        assert_eq!(g.thinkers[imp].height, height >> 2);

        g.thinkers[imp].tics = -1;
        g.thinkers[vile].movedir = 4;
        g.vile_chase(vile).unwrap();
        let body = &g.thinkers[imp];
        assert_eq!((body.health, body.height, body.target), (60, height, None));
        assert_eq!(body.flags & MF_CORPSE, 0);
        assert_eq!(g.thinkers[vile].state, S_VILE_HEAL1);
        assert_eq!(g.thinkers[vile].target, Some(player));
    }

    #[test]
    fn a_pain_elemental_stops_at_twenty_one_skulls() {
        let (mut g, _, pain) = fight(MT_PAIN, 120);
        for _ in 0..20 {
            g.spawn_mobj(200 * FRACUNIT, 200 * FRACUNIT, 0, MT_SKULL);
        }
        g.pain_attack(pain).unwrap();
        assert_eq!(count(&g, MT_SKULL), 21);
        let skull = g.thinkers.mobjs().last().unwrap();
        assert!(skull.flags & MF_SKULLFLY != 0 && skull.momx < 0);
        g.pain_attack(pain).unwrap();
        assert_eq!(count(&g, MT_SKULL), 21);
    }

    #[test]
    fn a_skull_stops_a_monster_that_it_wakes() {
        let (mut g, player, skull) = fight(MT_SKULL, 150);
        let demon = g.spawn_mobj(150 * FRACUNIT, 64 * FRACUNIT, 0, MT_SERGEANT);
        g.thinkers[skull].target = Some(demon);
        g.skull_attack(skull).unwrap();
        // Pain would keep it from moving.
        g.defs.mobjinfo[MT_SERGEANT].painchance = 0;
        g.thinkers[demon].momx = 5;
        g.thinkers[demon].target = Some(player);
        let x = g.thinkers[skull].x - 20 * FRACUNIT;
        assert!(!g.try_move(skull, x, 64 * FRACUNIT).unwrap());
        assert_eq!(g.thinkers[demon].target, Some(skull));
        assert_eq!(g.thinkers[demon].state, g.defs.mobjinfo[MT_SERGEANT].spawnstate);
        assert_ne!(g.thinkers[skull].flags & MF_SKULLFLY, 0);
    }
}
