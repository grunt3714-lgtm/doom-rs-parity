//! What the player does in a tic (`p_user.c`).

use crate::{
    fixed::{self, Fixed, FRACBITS, FRACUNIT},
    game::*,
    info::*,
    items::*,
    mobj::{Mobj, VIEWHEIGHT},
    stop::Stop,
    tables::{
        finecosine, point_to_angle2, Angle, ANG180, ANG90, ANGLETOFINESHIFT, FINEANGLES, FINEMASK,
        FINESINE,
    },
    thinker::ThinkerId,
};

/// The colour map that shows the world inverted.
const INVERSECOLORMAP: i32 = 32;

/// The most the view moves up and down: 16 units.
const MAXBOB: Fixed = 0x10_0000;

const ANG5: Angle = ANG90 / 18;

impl Game {
    /// `P_Thrust`
    fn thrust(&mut self, angle: Angle, speed: Fixed) {
        let angle = (angle >> ANGLETOFINESHIFT) as usize;
        let mo = self.player_mo();
        let mo = &mut self.thinkers[mo];
        mo.momx = mo.momx.wrapping_add(fixed::mul(speed, finecosine(angle)));
        mo.momy = mo.momy.wrapping_add(fixed::mul(speed, FINESINE[angle]));
    }

    /// `P_CalcHeight`: the height of the eyes.
    fn calc_height(&mut self) {
        let mo = self.player_mo();
        let mo = &self.thinkers[mo];
        let player = &mut self.players[self.who];
        // The weapon swings with this in the air, too.
        let speed = fixed::mul(mo.momx, mo.momx).wrapping_add(fixed::mul(mo.momy, mo.momy));
        player.bob = (speed >> 2).min(MAXBOB);

        if player.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            // The original stays below the ceiling here, and then does not.
            player.viewz = mo.z.wrapping_add(player.viewheight);
            return;
        }

        let angle = ((FINEANGLES / 20) as i32).wrapping_mul(self.leveltime) as usize & FINEMASK;
        let bob = fixed::mul(player.bob / 2, FINESINE[angle]);

        if player.state == PlayerState::Live {
            player.viewheight = player.viewheight.wrapping_add(player.deltaviewheight);
            if player.viewheight > VIEWHEIGHT {
                player.viewheight = VIEWHEIGHT;
                player.deltaviewheight = 0;
            }
            if player.viewheight < VIEWHEIGHT / 2 {
                player.viewheight = VIEWHEIGHT / 2;
                if player.deltaviewheight <= 0 {
                    player.deltaviewheight = 1;
                }
            }
            if player.deltaviewheight != 0 {
                player.deltaviewheight = player.deltaviewheight.wrapping_add(FRACUNIT / 4);
                if player.deltaviewheight == 0 {
                    player.deltaviewheight = 1;
                }
            }
        }
        let viewz = mo.z.wrapping_add(player.viewheight).wrapping_add(bob);
        player.viewz = viewz.min(mo.ceilingz.wrapping_sub(4 * FRACUNIT));
    }

    /// Whether the player stands, which `calc_height` needs to know.
    fn find_ground(&mut self) {
        let mo = self.player_mo();
        let mo = &self.thinkers[mo];
        self.onground = mo.z <= mo.floorz;
    }

    /// `P_MovePlayer`
    fn move_player(&mut self) -> Result<(), Stop> {
        let cmd = self.players[self.who].cmd;
        let id = self.player_mo();
        let mo = &mut self.thinkers[id];
        let turn = i32::from(cmd.angleturn) << FRACBITS;
        mo.angle = mo.angle.wrapping_add(turn as Angle);
        let angle = mo.angle;
        self.find_ground();
        // No control in the air.
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(angle, i32::from(cmd.forwardmove) * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(angle.wrapping_sub(ANG90), i32::from(cmd.sidemove) * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.thinkers[id].state == S_PLAY {
            self.set_mobj_state(id, S_PLAY_RUN1)?;
        }
        Ok(())
    }

    /// `P_DeathThink`: the player falls down and turns to the killer.
    fn death_think(&mut self) -> Result<(), Stop> {
        self.move_psprites()?;
        let player = &mut self.players[self.who];
        if player.viewheight > 6 * FRACUNIT {
            player.viewheight -= FRACUNIT;
        }
        player.viewheight = player.viewheight.max(6 * FRACUNIT);
        player.deltaviewheight = 0;
        self.find_ground();
        self.calc_height();

        let id = self.player_mo();
        let attacker = self.players[self.who].attacker.filter(|&a| a != id);
        let mut fades = true;
        if let Some(killer) = attacker {
            let Mobj { x, y, .. } = self.thinkers[killer];
            let mo = &mut self.thinkers[id];
            let angle = point_to_angle2(mo.x, mo.y, x, y);
            let delta = angle.wrapping_sub(mo.angle);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                mo.angle = angle;
            } else {
                // The red goes when the killer is in view.
                fades = false;
                let turn = if delta < ANG180 { ANG5 } else { ANG5.wrapping_neg() };
                mo.angle = mo.angle.wrapping_add(turn);
            }
        }
        if fades && self.players[self.who].damagecount != 0 {
            self.players[self.who].damagecount -= 1;
        }
        if self.players[self.who].cmd.buttons & BT_USE != 0 {
            self.players[self.who].state = PlayerState::Reborn;
        }
        Ok(())
    }

    /// `P_PlayerThink`
    pub(crate) fn player_think(&mut self) -> Result<(), Stop> {
        let id = self.player_mo();
        let mo = &mut self.thinkers[id];
        if self.players[self.who].cheats & CF_NOCLIP != 0 {
            mo.flags |= MF_NOCLIP;
        } else {
            mo.flags &= !MF_NOCLIP;
        }

        // The chainsaw pulls forward.
        if mo.flags & MF_JUSTATTACKED != 0 {
            let cmd = &mut self.players[self.who].cmd;
            cmd.angleturn = 0;
            cmd.forwardmove = (0xc800 / 512) as i8;
            cmd.sidemove = 0;
            mo.flags &= !MF_JUSTATTACKED;
        }

        if self.players[self.who].state == PlayerState::Dead {
            return self.death_think();
        }

        // No moving for a while after a teleport.
        if mo.reactiontime != 0 {
            mo.reactiontime = mo.reactiontime.wrapping_sub(1);
        } else {
            self.move_player()?;
        }
        self.calc_height();

        let sector = self.level.subsectors[self.thinkers[id].subsector].sector;
        if self.level.sectors[sector].special != 0 {
            self.player_in_special_sector(sector)?;
        }

        if self.players[self.who].cmd.buttons & BT_SPECIAL != 0 {
            self.players[self.who].cmd.buttons = 0;
        }
        let buttons = self.players[self.who].cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            self.change_weapon(usize::from((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT));
        }
        if buttons & BT_USE == 0 {
            self.players[self.who].usedown = false;
        } else if !self.players[self.who].usedown {
            self.use_lines()?;
            self.players[self.who].usedown = true;
        }

        self.move_psprites()?;
        self.run_down_powers(id);
        Ok(())
    }

    /// The change of weapon that a number key asks for. It happens when the
    /// weapon is ready.
    fn change_weapon(&mut self, mut new: usize) {
        let player = &mut self.players[self.who];
        // Two keys stand for two weapons each.
        if new == WP_FIST
            && player.weaponowned[WP_CHAINSAW]
            && !(player.readyweapon == WP_CHAINSAW && player.powers[PW_STRENGTH] != 0)
        {
            new = WP_CHAINSAW;
        }
        if self.mode == GameMode::Commercial
            && new == WP_SHOTGUN
            && player.weaponowned[WP_SUPERSHOTGUN]
            && player.readyweapon != WP_SUPERSHOTGUN
        {
            new = WP_SUPERSHOTGUN;
        }
        // The shareware data has no pictures of these.
        let missing = self.mode == GameMode::Shareware && matches!(new, WP_PLASMA | WP_BFG);
        if player.weaponowned[new] && new != player.readyweapon && !missing {
            player.pendingweapon = new;
        }
    }

    /// Counts down powers and flashes, at the end of the player's tic.
    fn run_down_powers(&mut self, id: ThinkerId) {
        let player = &mut self.players[self.who];
        // This one counts up, to fade the red.
        if player.powers[PW_STRENGTH] != 0 {
            player.powers[PW_STRENGTH] = player.powers[PW_STRENGTH].wrapping_add(1);
        }
        if player.powers[PW_INVISIBILITY] == 1 {
            self.thinkers[id].flags &= !MF_SHADOW;
        }
        let powers = [PW_INVULNERABILITY, PW_INVISIBILITY, PW_INFRARED, PW_IRONFEET];
        for power in powers {
            if player.powers[power] != 0 {
                player.powers[power] = player.powers[power].wrapping_sub(1);
            }
        }
        if player.damagecount != 0 {
            player.damagecount = player.damagecount.wrapping_sub(1);
        }
        if player.bonuscount != 0 {
            player.bonuscount = player.bonuscount.wrapping_sub(1);
        }

        // They blink before they end.
        let shows = |tics: i32| tics > 4 * 32 || tics & 8 != 0;
        let invulnerable = player.powers[PW_INVULNERABILITY];
        let infrared = player.powers[PW_INFRARED];
        player.fixedcolormap = if invulnerable != 0 {
            i32::from(shows(invulnerable)) * INVERSECOLORMAP
        } else {
            i32::from(infrared != 0 && shows(infrared))
        };
    }
}
