//! The weapon in the player's hands (`p_pspr.c`): raising, holding and
//! lowering it. Firing is not ported yet.

use crate::{
    fixed::{self, Fixed, FRACBITS, FRACUNIT},
    game::{Game, PlayerState, BT_ATTACK},
    info::*,
    items::{WP_BFG, WP_CHAINSAW, WP_MISSILE, WP_NOCHANGE},
    sounds::{SFX_SAWIDL, SFX_SAWUP},
    stop::Stop,
    tables::{finecosine, FINEANGLES, FINEMASK, FINESINE},
    unported::SoundOrigin,
};

/// Places in `Player::psprites`: the weapon and the flash of its muzzle.
pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;
pub const NUMPSPRITES: usize = 2;

const LOWERSPEED: Fixed = 6 * FRACUNIT;
const RAISESPEED: Fixed = 6 * FRACUNIT;
const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
const WEAPONTOP: Fixed = 32 * FRACUNIT;

/// `pspdef_t`: a picture that is drawn over the view.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Psprite {
    /// An `S_` number. `None` is not shown.
    pub state: Option<i32>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

impl Game {
    /// `P_SetPsprite`
    pub(crate) fn set_psprite(&mut self, position: usize, mut state: i32) -> Result<(), Stop> {
        loop {
            let psp = &mut self.player.psprites[position];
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
            let psp = &self.player.psprites[position];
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
            other => Stop::unported(&format!("A_{other:?}")),
        }
    }

    /// `P_SetupPsprites`: at the start of a level.
    pub(crate) fn setup_psprites(&mut self) -> Result<(), Stop> {
        for psp in &mut self.player.psprites {
            psp.state = None;
        }
        self.player.pendingweapon = self.player.readyweapon;
        self.bring_up_weapon()
    }

    /// `P_BringUpWeapon`: starts to raise the pending weapon from the bottom
    /// of the screen.
    fn bring_up_weapon(&mut self) -> Result<(), Stop> {
        let player = &mut self.player;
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

    /// `A_WeaponReady`: the weapon can be fired or changed.
    fn weapon_ready(&mut self, position: usize) -> Result<(), Stop> {
        let mo = self.player_mo();
        // Get out of the attack.
        if matches!(self.thinkers[mo].state, S_PLAY_ATK1 | S_PLAY_ATK2) {
            self.set_mobj_state(mo, S_PLAY)?;
        }
        let weapon = self.player.readyweapon;
        if weapon == WP_CHAINSAW && self.player.psprites[position].state == Some(S_SAW) {
            self.start_sound(SoundOrigin::Thing(mo), SFX_SAWIDL);
        }

        // Put it away for another one, or because the player is dead.
        if self.player.pendingweapon != WP_NOCHANGE || self.player.health == 0 {
            return self.set_psprite(PS_WEAPON, self.defs.weaponinfo[weapon].downstate);
        }

        if self.player.cmd.buttons & BT_ATTACK != 0 {
            // These two do not go on firing.
            if !self.player.attackdown || (weapon != WP_MISSILE && weapon != WP_BFG) {
                self.player.attackdown = true;
                return self.fire_weapon();
            }
        } else {
            self.player.attackdown = false;
        }

        // It swings with the player's steps.
        let angle = self.leveltime.wrapping_mul(128) as usize & FINEMASK;
        let bob = self.player.bob;
        let psp = &mut self.player.psprites[position];
        psp.sx = FRACUNIT.wrapping_add(fixed::mul(bob, finecosine(angle)));
        psp.sy = WEAPONTOP.wrapping_add(fixed::mul(bob, FINESINE[angle & (FINEANGLES / 2 - 1)]));
        Ok(())
    }

    /// `A_Lower`: lowers the weapon, and changes it at the bottom.
    fn lower(&mut self, position: usize) -> Result<(), Stop> {
        let psp = &mut self.player.psprites[position];
        psp.sy = psp.sy.wrapping_add(LOWERSPEED);
        if psp.sy < WEAPONBOTTOM {
            return Ok(());
        }
        if self.player.state == PlayerState::Dead {
            psp.sy = WEAPONBOTTOM;
            return Ok(());
        }
        if self.player.health == 0 {
            return self.set_psprite(PS_WEAPON, S_NULL);
        }
        self.player.readyweapon = self.player.pendingweapon;
        self.bring_up_weapon()
    }

    /// `A_Raise`
    fn raise(&mut self, position: usize) -> Result<(), Stop> {
        let psp = &mut self.player.psprites[position];
        psp.sy = psp.sy.wrapping_sub(RAISESPEED);
        if psp.sy > WEAPONTOP {
            return Ok(());
        }
        psp.sy = WEAPONTOP;
        let ready = self.defs.weaponinfo[self.player.readyweapon].readystate;
        self.set_psprite(PS_WEAPON, ready)
    }

    /// `P_MovePsprites`: every tic.
    pub(crate) fn move_psprites(&mut self) -> Result<(), Stop> {
        for position in 0..NUMPSPRITES {
            let psp = &mut self.player.psprites[position];
            // -1 stays for ever.
            if let Some(state) = psp.state.filter(|_| psp.tics != -1) {
                psp.tics = psp.tics.wrapping_sub(1);
                if psp.tics == 0 {
                    let next = self.defs.states[state as usize].nextstate;
                    self.set_psprite(position, next)?;
                }
            }
        }
        let Psprite { sx, sy, .. } = self.player.psprites[PS_WEAPON];
        let flash = &mut self.player.psprites[PS_FLASH];
        (flash.sx, flash.sy) = (sx, sy);
        Ok(())
    }
}
