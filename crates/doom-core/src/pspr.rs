//! The weapon in the player's hands (`p_pspr.c`): raising, holding, lowering
//! and firing it.

use crate::{
    attack::{MELEERANGE, MISSILERANGE},
    fixed::{self, Fixed, FRACBITS, FRACUNIT},
    game::{Game, GameMode, Player, PlayerState, Psprite, BT_ATTACK},
    info::*,
    items::*,
    sounds::*,
    stop::Stop,
    tables::{
        finecosine, point_to_angle2, Angle, ANG180, ANG90, ANGLETOFINESHIFT, FINEANGLES, FINEMASK,
        FINESINE,
    },
    thinker::ThinkerId,
    sound::SoundOrigin,
};

/// Places in `Player::psprites`: the weapon and the flash of its muzzle.
pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

const LOWERSPEED: Fixed = 6 * FRACUNIT;
const RAISESPEED: Fixed = 6 * FRACUNIT;
const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
const WEAPONTOP: Fixed = 32 * FRACUNIT;

impl Game {
    /// `P_SetPsprite`
    pub(crate) fn set_psprite(&mut self, position: usize, mut state: i32) -> Result<(), Stop> {
        loop {
            let psp = &mut self.players[self.who].psprites[position];
            if state == S_NULL {
                psp.state = None;
                return Ok(());
            }
            let st = self.defs.states[state as usize];
            psp.state = Some(state);
            psp.tics = st.tics;
            if st.misc1 != 0 {
                psp.sx = st.misc1 << FRACBITS;
                psp.sy = st.misc2 << FRACBITS;
            }
            if let Some(action) = st.action {
                self.psprite_action(action, position)?;
            }
            // The action may have set another state already.
            let psp = &self.players[self.who].psprites[position];
            let Some(now) = psp.state else {
                return Ok(());
            };
            if psp.tics != 0 {
                return Ok(());
            }
            state = self.defs.states[now as usize].nextstate;
        }
    }

    fn psprite_action(&mut self, action: Action, position: usize) -> Result<(), Stop> {
        match action {
            Action::WeaponReady => self.weapon_ready(position),
            Action::Lower => self.lower(position),
            Action::Raise => self.raise(position),
            Action::ReFire => self.refire(),
            Action::CheckReload => self.check_ammo().map(|_| ()),
            Action::GunFlash => {
                self.set_mobj_state(self.player_mo(), S_PLAY_ATK2)?;
                self.flash(0)
            }
            Action::Punch => self.punch(),
            Action::Saw => self.saw(),
            Action::FirePistol => self.fire_pistol(),
            Action::FireShotgun => self.fire_shotgun(),
            Action::FireShotgun2 => self.fire_super_shotgun(),
            Action::FireCGun => self.fire_chaingun(position),
            Action::FireMissile => {
                self.decrease_ammo(1)?;
                self.spawn_player_missile(MT_ROCKET)
            }
            Action::FirePlasma => {
                self.decrease_ammo(1)?;
                let picture = self.random.p_random() & 1;
                self.flash(picture)?;
                self.spawn_player_missile(MT_PLASMA)
            }
            Action::FireBFG => {
                self.decrease_ammo(self.defs.misc.bfg_cells_per_shot)?;
                self.spawn_player_missile(MT_BFG)
            }
            Action::BFGsound => self.weapon_sound(SFX_BFG),
            Action::OpenShotgun2 => self.weapon_sound(SFX_DBOPN),
            Action::LoadShotgun2 => self.weapon_sound(SFX_DBLOAD),
            Action::CloseShotgun2 => {
                self.weapon_sound(SFX_DBCLS)?;
                self.refire()
            }
            Action::Light0 => self.light(0),
            Action::Light1 => self.light(1),
            Action::Light2 => self.light(2),
            other => Stop::unported(&format!("A_{other:?}")),
        }
    }

    /// `P_SetupPsprites`: at the start of a level.
    pub(crate) fn setup_psprites(&mut self) -> Result<(), Stop> {
        for psp in &mut self.players[self.who].psprites {
            psp.state = None;
        }
        self.players[self.who].pendingweapon = self.players[self.who].readyweapon;
        self.bring_up_weapon()
    }

    /// `P_BringUpWeapon`: starts to raise the pending weapon from the bottom
    /// of the screen.
    fn bring_up_weapon(&mut self) -> Result<(), Stop> {
        let player = &mut self.players[self.who];
        let weapon = match player.pendingweapon {
            WP_NOCHANGE => player.readyweapon,
            pending => pending,
        };
        player.pendingweapon = WP_NOCHANGE;
        player.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        if weapon == WP_CHAINSAW {
            let from = SoundOrigin::Thing(self.player_mo());
            self.start_sound(from, SFX_SAWUP);
        }
        self.set_psprite(PS_WEAPON, self.defs.weaponinfo[weapon].upstate)
    }

    /// `P_DropWeapon`: the player died, so the weapon goes down.
    pub(crate) fn drop_weapon(&mut self) -> Result<(), Stop> {
        let down = self.defs.weaponinfo[self.players[self.who].readyweapon].downstate;
        self.set_psprite(PS_WEAPON, down)
    }

    /// `A_WeaponReady`: the weapon can be fired or changed.
    fn weapon_ready(&mut self, position: usize) -> Result<(), Stop> {
        let mo = self.player_mo();
        // Get out of the attack.
        if matches!(self.thinkers[mo].state, S_PLAY_ATK1 | S_PLAY_ATK2) {
            self.set_mobj_state(mo, S_PLAY)?;
        }
        let weapon = self.players[self.who].readyweapon;
        if weapon == WP_CHAINSAW && self.players[self.who].psprites[position].state == Some(S_SAW) {
            self.start_sound(SoundOrigin::Thing(mo), SFX_SAWIDL);
        }

        // Put it away for another one, or because the player is dead.
        let player = &self.players[self.who];
        if player.pendingweapon != WP_NOCHANGE || player.health == 0 {
            return self.set_psprite(PS_WEAPON, self.defs.weaponinfo[weapon].downstate);
        }

        if self.players[self.who].cmd.buttons & BT_ATTACK != 0 {
            // These two do not go on firing.
            if !self.players[self.who].attackdown || (weapon != WP_MISSILE && weapon != WP_BFG) {
                self.players[self.who].attackdown = true;
                return self.fire_weapon();
            }
        } else {
            self.players[self.who].attackdown = false;
        }

        // It swings with the player's steps.
        let angle = self.leveltime.wrapping_mul(128) as usize & FINEMASK;
        let bob = self.players[self.who].bob;
        let psp = &mut self.players[self.who].psprites[position];
        psp.sx = FRACUNIT.wrapping_add(fixed::mul(bob, finecosine(angle)));
        psp.sy = WEAPONTOP.wrapping_add(fixed::mul(bob, FINESINE[angle & (FINEANGLES / 2 - 1)]));
        Ok(())
    }

    /// `A_Lower`: lowers the weapon, and changes it at the bottom.
    fn lower(&mut self, position: usize) -> Result<(), Stop> {
        let psp = &mut self.players[self.who].psprites[position];
        psp.sy = psp.sy.wrapping_add(LOWERSPEED);
        if psp.sy < WEAPONBOTTOM {
            return Ok(());
        }
        if self.players[self.who].state == PlayerState::Dead {
            psp.sy = WEAPONBOTTOM;
            return Ok(());
        }
        if self.players[self.who].health == 0 {
            return self.set_psprite(PS_WEAPON, S_NULL);
        }
        self.players[self.who].readyweapon = self.players[self.who].pendingweapon;
        self.bring_up_weapon()
    }

    /// `A_Raise`
    fn raise(&mut self, position: usize) -> Result<(), Stop> {
        let psp = &mut self.players[self.who].psprites[position];
        psp.sy = psp.sy.wrapping_sub(RAISESPEED);
        if psp.sy > WEAPONTOP {
            return Ok(());
        }
        psp.sy = WEAPONTOP;
        let ready = self.defs.weaponinfo[self.players[self.who].readyweapon].readystate;
        self.set_psprite(PS_WEAPON, ready)
    }

    fn weapon_sound(&mut self, sound: i32) -> Result<(), Stop> {
        self.start_sound(SoundOrigin::Thing(self.player_mo()), sound);
        Ok(())
    }

    /// `A_Light0` to `A_Light2`: a shot lights up everything.
    fn light(&mut self, light: i32) -> Result<(), Stop> {
        self.players[self.who].extralight = light;
        Ok(())
    }

    /// Shows the flash of the weapon, or the picture so many after its first.
    fn flash(&mut self, picture: i32) -> Result<(), Stop> {
        let first = self.defs.weaponinfo[self.players[self.who].readyweapon].flashstate;
        self.set_psprite(PS_FLASH, first + picture)
    }

    /// `P_CheckAmmo`: whether there is enough for a shot. If not, the player
    /// changes to another weapon.
    fn check_ammo(&mut self) -> Result<bool, Stop> {
        let weapon = self.players[self.who].readyweapon;
        let ammo = self.defs.weaponinfo[weapon].ammo;
        let count = match weapon {
            WP_BFG => self.defs.misc.bfg_cells_per_shot,
            WP_SUPERSHOTGUN => 2,
            _ => 1,
        };
        if ammo == AM_NOAMMO || *self.players[self.who].ammo_of_kind(ammo)? >= count {
            return Ok(true);
        }

        let p = &mut self.players[self.who];
        let owned = p.weaponowned;
        let [clip, shell, cell, misl] = p.ammo;
        let (shareware, commercial) = (
            self.mode == GameMode::Shareware,
            self.mode == GameMode::Commercial,
        );
        p.pendingweapon = if owned[WP_PLASMA] && cell != 0 && !shareware {
            WP_PLASMA
        } else if owned[WP_SUPERSHOTGUN] && shell > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if owned[WP_CHAINGUN] && clip != 0 {
            WP_CHAINGUN
        } else if owned[WP_SHOTGUN] && shell != 0 {
            WP_SHOTGUN
        } else if clip != 0 {
            WP_PISTOL
        } else if owned[WP_CHAINSAW] {
            WP_CHAINSAW
        } else if owned[WP_MISSILE] && misl != 0 {
            WP_MISSILE
        } else if owned[WP_BFG] && cell > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        self.set_psprite(PS_WEAPON, self.defs.weaponinfo[weapon].downstate)?;
        Ok(false)
    }

    /// `DecreaseAmmo`, for the weapon in use.
    fn decrease_ammo(&mut self, amount: i32) -> Result<(), Stop> {
        let kind = self.defs.weaponinfo[self.players[self.who].readyweapon].ammo;
        let ammo = self.players[self.who].ammo_of_kind(kind)?;
        *ammo = ammo.wrapping_sub(amount);
        Ok(())
    }

    /// `P_FireWeapon`
    fn fire_weapon(&mut self) -> Result<(), Stop> {
        if !self.check_ammo()? {
            return Ok(());
        }
        let mo = self.player_mo();
        self.set_mobj_state(mo, S_PLAY_ATK1)?;
        let attack = self.defs.weaponinfo[self.players[self.who].readyweapon].atkstate;
        self.set_psprite(PS_WEAPON, attack)?;
        self.noise_alert(mo, mo);
        Ok(())
    }

    /// `A_ReFire`: goes on firing while the button is down.
    fn refire(&mut self) -> Result<(), Stop> {
        let p = &mut self.players[self.who];
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            p.refire = p.refire.wrapping_add(1);
            return self.fire_weapon();
        }
        p.refire = 0;
        self.check_ammo()?;
        Ok(())
    }

    /// The direction of a shot or blow that is not quite straight.
    fn scattered(&mut self, shift: u32) -> Angle {
        let angle = self.thinkers[self.player_mo()].angle;
        angle.wrapping_add((self.random.p_sub_random() << shift) as Angle)
    }

    /// The blow of `A_Punch` and `A_Saw`. The angle to what it hit.
    fn blow(&mut self, reach: Fixed, damage: i32) -> Result<Option<Angle>, Stop> {
        let mo = self.player_mo();
        let angle = self.scattered(18);
        let target = self.aim_line_attack(Some(mo), angle, reach)?;
        let slope = target.map_or(0, |(_, slope)| slope);
        self.line_attack(mo, angle, reach, slope, damage)?;
        // It may have moved when it was hit.
        let mo = &self.thinkers[mo];
        let hit = target.map(|(id, _)| &self.thinkers[id]);
        Ok(hit.map(|hit| point_to_angle2(mo.x, mo.y, hit.x, hit.y)))
    }

    /// `A_Punch`
    fn punch(&mut self) -> Result<(), Stop> {
        let mut damage = (self.random.p_random() % 10 + 1) << 1;
        if self.players[self.who].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        if let Some(angle) = self.blow(MELEERANGE, damage)? {
            self.weapon_sound(SFX_PUNCH)?;
            let mo = self.player_mo();
            self.thinkers[mo].angle = angle;
        }
        Ok(())
    }

    /// `A_Saw`
    fn saw(&mut self) -> Result<(), Stop> {
        let damage = 2 * (self.random.p_random() % 10 + 1);
        // One more than the reach of a fist, so that there are sparks.
        let Some(angle) = self.blow(MELEERANGE + 1, damage)? else {
            return self.weapon_sound(SFX_SAWFUL);
        };
        self.weapon_sound(SFX_SAWHIT)?;

        // Turn to the target, but not all at once.
        const STEP: Angle = ANG90 / 20;
        let mo = self.player_mo();
        let mo = &mut self.thinkers[mo];
        let delta = angle.wrapping_sub(mo.angle);
        mo.angle = if delta > ANG180 {
            if (delta as i32) < -(STEP as i32) {
                angle.wrapping_add(ANG90 / 21)
            } else {
                mo.angle.wrapping_sub(STEP)
            }
        } else if delta > STEP {
            angle.wrapping_sub(ANG90 / 21)
        } else {
            mo.angle.wrapping_add(STEP)
        };
        mo.flags |= MF_JUSTATTACKED;
        Ok(())
    }

    /// `P_BulletSlope`: so that bullets go up or down to a target.
    fn aim_bullets(&mut self) -> Result<(), Stop> {
        let (_, target) = self.aim_near(self.player_mo())?;
        self.bulletslope = target.map_or(0, |(_, slope)| slope);
        Ok(())
    }

    /// `P_GunShot`
    fn gun_shot(&mut self, accurate: bool) -> Result<(), Stop> {
        let mo = self.player_mo();
        let damage = 5 * (self.random.p_random() % 3 + 1);
        let angle = if accurate {
            self.thinkers[mo].angle
        } else {
            self.scattered(18)
        };
        self.line_attack(mo, angle, MISSILERANGE, self.bulletslope, damage)
    }

    /// What firing any gun starts with.
    fn start_shot(&mut self, sound: i32, ammo: i32, picture: i32) -> Result<(), Stop> {
        self.weapon_sound(sound)?;
        self.set_mobj_state(self.player_mo(), S_PLAY_ATK2)?;
        self.decrease_ammo(ammo)?;
        self.flash(picture)?;
        self.aim_bullets()
    }

    /// `A_FirePistol`: the first shot is accurate.
    fn fire_pistol(&mut self) -> Result<(), Stop> {
        self.start_shot(SFX_PISTOL, 1, 0)?;
        self.gun_shot(self.players[self.who].refire == 0)
    }

    /// `A_FireShotgun`
    fn fire_shotgun(&mut self) -> Result<(), Stop> {
        self.start_shot(SFX_SHOTGN, 1, 0)?;
        (0..7).try_for_each(|_| self.gun_shot(false))
    }

    /// `A_FireShotgun2`: wider, and up and down, too.
    fn fire_super_shotgun(&mut self) -> Result<(), Stop> {
        self.start_shot(SFX_DSHTGN, 2, 0)?;
        let mo = self.player_mo();
        for _ in 0..20 {
            let damage = 5 * (self.random.p_random() % 3 + 1);
            let angle = self.scattered(ANGLETOFINESHIFT);
            let slope = self.bulletslope.wrapping_add(self.random.p_sub_random() << 5);
            self.line_attack(mo, angle, MISSILERANGE, slope, damage)?;
        }
        Ok(())
    }

    /// `A_FireCGun`: two shots, each with its flash. The last bullet has only
    /// one.
    fn fire_chaingun(&mut self, position: usize) -> Result<(), Stop> {
        let kind = self.defs.weaponinfo[self.players[self.who].readyweapon].ammo;
        if *self.players[self.who].ammo_of_kind(kind)? == 0 {
            return self.weapon_sound(SFX_PISTOL);
        }
        let state = self.players[self.who].psprites[position].state.unwrap_or(S_CHAIN1);
        self.start_shot(SFX_PISTOL, 1, state - S_CHAIN1)?;
        self.gun_shot(self.players[self.who].refire == 0)
    }

    /// `A_BFGSpray`: hits everything that the player could see from where they
    /// are now, in the direction of the shot.
    pub(crate) fn bfg_spray(&mut self, mo: ThinkerId) -> Result<(), Stop> {
        let shooter = self.thinkers[mo].target;
        for i in 0..40 {
            let ahead = self.thinkers[mo].angle;
            let angle = ahead.wrapping_sub(ANG90 / 2).wrapping_add(ANG90 / 40 * i);
            let target = self.aim_line_attack(shooter, angle, 16 * 64 * FRACUNIT)?;
            let Some((target, _)) = target else {
                continue;
            };
            let t = &self.thinkers[target];
            let (x, y, z) = (t.x, t.y, t.z.wrapping_add(t.height >> 2));
            self.spawn_mobj(x, y, z, MT_EXTRABFG);
            let damage = (0..15).map(|_| (self.random.p_random() & 7) + 1).sum();
            self.damage_mobj(target, shooter, shooter, damage)?;
        }
        Ok(())
    }

    /// `P_MovePsprites`: every tic.
    pub(crate) fn move_psprites(&mut self) -> Result<(), Stop> {
        for position in 0..NUMPSPRITES {
            let psp = &mut self.players[self.who].psprites[position];
            // -1 stays for ever.
            if let Some(state) = psp.state.filter(|_| psp.tics != -1) {
                psp.tics = psp.tics.wrapping_sub(1);
                if psp.tics == 0 {
                    let next = self.defs.states[state as usize].nextstate;
                    self.set_psprite(position, next)?;
                }
            }
        }
        let Psprite { sx, sy, .. } = self.players[self.who].psprites[PS_WEAPON];
        let flash = &mut self.players[self.who].psprites[PS_FLASH];
        (flash.sx, flash.sy) = (sx, sy);
        Ok(())
    }
}

impl Player {
    /// The ammunition of this kind. Behind the four kinds lies `maxammo`, and
    /// a weapon that a patch gives such a kind uses that up.
    fn ammo_of_kind(&mut self, kind: i32) -> Result<&mut i32, Stop> {
        let mut all = self.ammo.iter_mut().chain(&mut self.maxammo);
        let ammo = usize::try_from(kind).ok().and_then(|kind| all.nth(kind));
        ammo.ok_or_else(|| Stop::Unported(format!("a weapon with ammunition of kind {kind}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    fn start(things: &[&[i16]]) -> Game {
        let mut g = room(0, things);
        g.init_new(2, 1, 1).unwrap();
        g
    }

    #[test]
    fn without_ammunition_the_next_best_weapon_comes() {
        let mut g = start(&[PLAYER]);
        g.players[g.who].weaponowned = [true; NUMWEAPONS];
        let next = |g: &mut Game, weapon, ammo| {
            (g.players[g.who].readyweapon, g.players[g.who].ammo) = (weapon, ammo);
            g.players[g.who].psprites[PS_WEAPON].sy = WEAPONTOP;
            let enough = g.check_ammo().unwrap();
            (!enough).then_some(g.players[g.who].pendingweapon)
        };
        assert_eq!(next(&mut g, WP_PISTOL, [1, 0, 0, 0]), None);
        assert_eq!(next(&mut g, WP_FIST, [0; 4]), None);
        assert_eq!(next(&mut g, WP_PISTOL, [0, 0, 0, 1]), Some(WP_CHAINSAW));
        // The shareware data has neither of the two weapons for cells.
        assert_eq!(next(&mut g, WP_MISSILE, [0, 1, 99, 0]), Some(WP_SHOTGUN));
        g.mode = GameMode::Commercial;
        assert_eq!(next(&mut g, WP_SUPERSHOTGUN, [1, 1, 0, 0]), Some(WP_CHAINGUN));
        assert_eq!(next(&mut g, WP_MISSILE, [1, 3, 0, 0]), Some(WP_SUPERSHOTGUN));
        assert_eq!(next(&mut g, WP_BFG, [1, 3, 39, 0]), Some(WP_PLASMA));
        g.players[g.who].weaponowned = [false; NUMWEAPONS];
        assert_eq!(next(&mut g, WP_PISTOL, [0; 4]), Some(WP_FIST));
    }

    #[test]
    fn a_patched_weapon_can_use_up_the_room_for_ammunition() {
        let mut g = start(&[PLAYER]);
        g.defs.weaponinfo[WP_PISTOL].ammo = 6;
        g.decrease_ammo(1).unwrap();
        assert_eq!(g.players[g.who].maxammo, [200, 50, 299, 50]);
        g.defs.weaponinfo[WP_PISTOL].ammo = 8;
        assert!(matches!(g.decrease_ammo(1), Err(Stop::Unported(_))));
    }

    #[test]
    fn a_blow_turns_the_player_to_the_target() {
        // A barrel in reach, not quite ahead.
        let mut g = start(&[PLAYER, &[68, 100, 0, 2035, 7]]);
        let mo = g.player_mo();
        let barrel = g.thinkers.iter().last().unwrap().0;
        g.punch().unwrap();
        assert!(g.thinkers[barrel].health < 20);
        let turned = g.thinkers[mo].angle;
        assert!(turned > 0x3b00_0000 && turned < 0x3c00_0000, "{turned:x}");
        // The chainsaw turns past it, and pulls.
        g.thinkers[barrel].health = 99;
        g.saw().unwrap();
        assert_eq!(g.thinkers[mo].angle, turned + ANG90 / 20);
        assert_ne!(g.thinkers[mo].flags & MF_JUSTATTACKED, 0);
    }

    #[test]
    fn a_rocket_flies_to_what_is_almost_ahead() {
        let mut g = start(&[PLAYER, &[74, 200, 0, 2035, 7]]);
        g.spawn_player_missile(MT_ROCKET).unwrap();
        let rocket = g.thinkers.mobjs().last().unwrap();
        assert_eq!((rocket.kind, rocket.target), (MT_ROCKET, g.players[g.who].mo));
        assert_eq!(rocket.angle, 0x3c00_0000);
        // The barrel is lower than the hands.
        assert!(rocket.momz < 0);
    }
}
