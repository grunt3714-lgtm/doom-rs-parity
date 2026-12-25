//! What things do to each other when they meet (`p_inter.c`): picking up,
//! damage and death.

use crate::{
    fixed::{self, Fixed, FRACUNIT},
    game::{
        Game, GameMode, Player, PlayerState, CF_GODMODE, IT_BLUECARD, IT_BLUESKULL, IT_REDCARD,
        IT_REDSKULL, IT_YELLOWCARD, IT_YELLOWSKULL, SK_BABY, SK_NIGHTMARE, TICRATE,
    },
    info::*,
    items::*,
    mobj::ONFLOORZ,
    sounds::{SFX_GETPOW, SFX_ITEMUP, SFX_WPNUP},
    stop::Stop,
    strings::*,
    tables::{finecosine, point_to_angle2, ANG180, ANGLETOFINESHIFT, FINESINE},
    thinker::ThinkerId,
    sound::SoundOrigin,
};

/// `MAXHEALTH`: the most that a stimpack or a medikit gives.
const MAXHEALTH: i32 = 100;

/// `BONUSADD`: how much brighter the screen gets with everything picked up.
const BONUSADD: i32 = 6;

const INVULNTICS: i32 = 30 * TICRATE;
const INVISTICS: i32 = 60 * TICRATE;
const INFRATICS: i32 = 120 * TICRATE;
const IRONTICS: i32 = 60 * TICRATE;

/// `BASETHRESHOLD`: for so long a monster stays after the one who hurt it.
const BASETHRESHOLD: i32 = 100;

impl Player {
    /// `P_GiveArmor`
    fn give_armor(&mut self, class: i32) -> bool {
        let points = class.wrapping_mul(100);
        if self.armorpoints >= points {
            return false;
        }
        self.armortype = class;
        self.armorpoints = points;
        true
    }

    /// `P_GiveCard`
    fn give_card(&mut self, card: usize) {
        if !self.cards[card] {
            self.bonuscount = BONUSADD;
            self.cards[card] = true;
        }
    }
}

impl Game {
    /// `P_GiveAmmo`: so many clips, or half a one for 0. Whether the player
    /// took any. With the first of its kind a better weapon comes up.
    fn give_ammo(&mut self, ammo: i32, clips: i32) -> Result<bool, Stop> {
        if ammo == AM_NOAMMO {
            return Ok(false);
        }
        let kind = usize::try_from(ammo).ok().filter(|&kind| kind < NUMAMMO);
        let kind = kind.ok_or_else(|| format!("P_GiveAmmo: bad type {ammo}"))?;
        let player = &mut self.players[self.who];
        let old = player.ammo[kind];
        if old == player.maxammo[kind] {
            return Ok(false);
        }

        let mut num = match clips {
            0 => self.defs.clipammo[kind] / 2,
            n => n.wrapping_mul(self.defs.clipammo[kind]),
        };
        if self.skill == SK_BABY || self.skill == SK_NIGHTMARE {
            num = num.wrapping_mul(2);
        }
        player.ammo[kind] = old.wrapping_add(num).min(player.maxammo[kind]);
        if old != 0 {
            return Ok(true);
        }

        let ready = player.readyweapon;
        let weak = matches!(ready, WP_FIST | WP_PISTOL);
        let owned = |weapon: usize| player.weaponowned[weapon].then_some(weapon);
        let better = match ammo {
            AM_CLIP if ready == WP_FIST => owned(WP_CHAINGUN).or(Some(WP_PISTOL)),
            AM_SHELL if weak => owned(WP_SHOTGUN),
            AM_CELL if weak => owned(WP_PLASMA),
            AM_MISL if ready == WP_FIST => owned(WP_MISSILE),
            _ => None,
        };
        if let Some(weapon) = better {
            player.pendingweapon = weapon;
        }
        Ok(true)
    }

    /// `P_GiveWeapon`, with some ammunition: less with one that a monster
    /// dropped. Whether the player took anything.
    fn give_weapon(&mut self, weapon: usize, dropped: bool) -> Result<bool, Stop> {
        if self.netgame && !dropped {
            // It stays for the others.
            if !self.players[self.who].weaponowned[weapon] {
                self.players[self.who].bonuscount += BONUSADD;
                self.players[self.who].weaponowned[weapon] = true;
                self.give_ammo(self.defs.weaponinfo[weapon].ammo, 2)?;
                self.players[self.who].pendingweapon = weapon;
                if self.who == self.console {
                    self.start_sound(SoundOrigin::Nowhere, SFX_WPNUP);
                }
            }
            return Ok(false);
        }
        let clips = if dropped { 1 } else { 2 };
        let gave_ammo = self.give_ammo(self.defs.weaponinfo[weapon].ammo, clips)?;
        let player = &mut self.players[self.who];
        let gave_weapon = !player.weaponowned[weapon];
        if gave_weapon {
            player.weaponowned[weapon] = true;
            player.pendingweapon = weapon;
        }
        Ok(gave_weapon || gave_ammo)
    }

    /// The health of the player and of the thing that is played, which are not
    /// the same.
    fn set_health(&mut self, health: i32) {
        self.players[self.who].health = health;
        let mo = self.player_mo();
        self.thinkers[mo].health = health;
    }

    /// `P_GiveBody`: health, up to 100. Whether the player needed any.
    fn give_body(&mut self, num: i32) -> bool {
        if self.players[self.who].health >= MAXHEALTH {
            return false;
        }
        self.set_health(self.players[self.who].health.wrapping_add(num).min(MAXHEALTH));
        true
    }

    /// `P_GivePower`
    pub(crate) fn give_power(&mut self, power: usize) -> bool {
        let tics = match power {
            PW_INVULNERABILITY => INVULNTICS,
            PW_INVISIBILITY => {
                let mo = self.player_mo();
                self.thinkers[mo].flags |= MF_SHADOW;
                INVISTICS
            }
            PW_INFRARED => INFRATICS,
            PW_IRONFEET => IRONTICS,
            PW_STRENGTH => {
                self.give_body(100);
                1
            }
            _ if self.players[self.who].powers[power] != 0 => return false,
            _ => 1,
        };
        self.players[self.who].powers[power] = tics;
        true
    }

    /// `P_TouchSpecialThing`: the player picks up a thing, if it is of use.
    /// What it is depends on its picture.
    pub(crate) fn touch_special_thing(
        &mut self,
        special: ThinkerId,
        toucher: ThinkerId,
    ) -> Result<(), Stop> {
        let who = self.thinkers[toucher].player.unwrap_or(self.who);
        self.as_player(who, |game| game.take(special, toucher))
    }

    fn take(&mut self, special: ThinkerId, toucher: ThinkerId) -> Result<(), Stop> {
        let (item, mo) = (&self.thinkers[special], &self.thinkers[toucher]);
        let delta = item.z.wrapping_sub(mo.z);
        // Out of reach, or a sliding body.
        if delta > mo.height || delta < -8 * FRACUNIT || mo.health <= 0 {
            return Ok(());
        }
        let dropped = item.flags & MF_DROPPED != 0;
        let counts = item.flags & MF_COUNTITEM != 0;
        let sprite = item.sprite;
        let misc = self.defs.misc;
        let health = self.players[self.who].health;
        let commercial = self.mode == GameMode::Commercial;

        let (taken, message) = match sprite {
            SPR_ARM1 => (self.players[self.who].give_armor(misc.green_armor_class), GOTARMOR),
            SPR_ARM2 => (self.players[self.who].give_armor(misc.blue_armor_class), GOTMEGA),

            // These go over 100%.
            SPR_BON1 => {
                self.set_health(health.wrapping_add(1).min(misc.max_health));
                (true, GOTHTHBONUS)
            }
            SPR_BON2 => {
                let player = &mut self.players[self.who];
                player.armorpoints = player.armorpoints.wrapping_add(1).min(misc.max_armor);
                if player.armortype == 0 {
                    player.armortype = 1;
                }
                (true, GOTARMBONUS)
            }
            SPR_SOUL => {
                let more = health.wrapping_add(misc.soulsphere_health);
                self.set_health(more.min(misc.max_soulsphere));
                (true, GOTSUPER)
            }
            SPR_MEGA if !commercial => (false, GOTMSPHERE),
            SPR_MEGA => {
                self.set_health(misc.megasphere_health);
                self.players[self.who].give_armor(2);
                (true, GOTMSPHERE)
            }

            SPR_BKEY => return self.pick_up_card(special, counts, IT_BLUECARD, GOTBLUECARD),
            SPR_YKEY => return self.pick_up_card(special, counts, IT_YELLOWCARD, GOTYELWCARD),
            SPR_RKEY => return self.pick_up_card(special, counts, IT_REDCARD, GOTREDCARD),
            SPR_BSKU => return self.pick_up_card(special, counts, IT_BLUESKULL, GOTBLUESKUL),
            SPR_YSKU => return self.pick_up_card(special, counts, IT_YELLOWSKULL, GOTYELWSKUL),
            SPR_RSKU => return self.pick_up_card(special, counts, IT_REDSKULL, GOTREDSKULL),

            SPR_STIM => (self.give_body(10), GOTSTIM),
            SPR_MEDI => {
                let taken = self.give_body(25);
                // The original asks too late: with a medikit nobody has less.
                let message = if self.players[self.who].health < 25 {
                    GOTMEDINEED
                } else {
                    GOTMEDIKIT
                };
                (taken, message)
            }

            SPR_PINV => (self.give_power(PW_INVULNERABILITY), GOTINVUL),
            SPR_PSTR => {
                self.give_power(PW_STRENGTH);
                if self.players[self.who].readyweapon != WP_FIST {
                    self.players[self.who].pendingweapon = WP_FIST;
                }
                (true, GOTBERSERK)
            }
            SPR_PINS => (self.give_power(PW_INVISIBILITY), GOTINVIS),
            SPR_SUIT => (self.give_power(PW_IRONFEET), GOTSUIT),
            SPR_PMAP => (self.give_power(PW_ALLMAP), GOTMAP),
            SPR_PVIS => (self.give_power(PW_INFRARED), GOTVISOR),

            SPR_CLIP => (self.give_ammo(AM_CLIP, i32::from(!dropped))?, GOTCLIP),
            SPR_AMMO => (self.give_ammo(AM_CLIP, 5)?, GOTCLIPBOX),
            SPR_ROCK => (self.give_ammo(AM_MISL, 1)?, GOTROCKET),
            SPR_BROK => (self.give_ammo(AM_MISL, 5)?, GOTROCKBOX),
            SPR_CELL => (self.give_ammo(AM_CELL, 1)?, GOTCELL),
            SPR_CELP => (self.give_ammo(AM_CELL, 5)?, GOTCELLBOX),
            SPR_SHEL => (self.give_ammo(AM_SHELL, 1)?, GOTSHELLS),
            SPR_SBOX => (self.give_ammo(AM_SHELL, 5)?, GOTSHELLBOX),
            SPR_BPAK => {
                let player = &mut self.players[self.who];
                if !player.backpack {
                    player.maxammo = player.maxammo.map(|n| n.wrapping_mul(2));
                    player.backpack = true;
                }
                for ammo in 0..NUMAMMO as i32 {
                    self.give_ammo(ammo, 1)?;
                }
                (true, GOTBACKPACK)
            }

            SPR_BFUG => (self.give_weapon(WP_BFG, false)?, GOTBFG9000),
            SPR_MGUN => (self.give_weapon(WP_CHAINGUN, dropped)?, GOTCHAINGUN),
            SPR_CSAW => (self.give_weapon(WP_CHAINSAW, false)?, GOTCHAINSAW),
            SPR_LAUN => (self.give_weapon(WP_MISSILE, false)?, GOTLAUNCHER),
            SPR_PLAS => (self.give_weapon(WP_PLASMA, false)?, GOTPLASMA),
            SPR_SHOT => (self.give_weapon(WP_SHOTGUN, dropped)?, GOTSHOTGUN),
            SPR_SGN2 => (self.give_weapon(WP_SUPERSHOTGUN, dropped)?, GOTSHOTGUN2),
            _ => {
                let message = "P_SpecialThing: Unknown gettable thing";
                return Err(Stop::Fatal(message.into()));
            }
        };
        if taken {
            let sound = match sprite {
                SPR_SOUL | SPR_MEGA | SPR_PINV | SPR_PSTR | SPR_PINS | SPR_SUIT | SPR_PMAP
                | SPR_PVIS => SFX_GETPOW,
                SPR_BFUG | SPR_MGUN | SPR_CSAW | SPR_LAUN | SPR_PLAS | SPR_SHOT | SPR_SGN2 => {
                    SFX_WPNUP
                }
                _ => SFX_ITEMUP,
            };
            self.tell(message);
            self.pick_up(special, counts, sound);
        }
        Ok(())
    }

    /// A key is always taken, but only the first of its kind is news.
    fn pick_up_card(
        &mut self,
        special: ThinkerId,
        counts: bool,
        card: usize,
        message: &str,
    ) -> Result<(), Stop> {
        if !self.players[self.who].cards[card] {
            self.tell(message);
        }
        self.players[self.who].give_card(card);
        // Keys stay for the others.
        if !self.netgame {
            self.pick_up(special, counts, SFX_ITEMUP);
        }
        Ok(())
    }

    /// The end of `P_TouchSpecialThing`, when something was picked up.
    fn pick_up(&mut self, special: ThinkerId, counts: bool, sound: i32) {
        self.players[self.who].itemcount += i32::from(counts);
        self.remove_mobj(special);
        self.players[self.who].bonuscount += BONUSADD;
        if self.who == self.console {
            self.start_sound(SoundOrigin::Nowhere, sound);
        }
    }

    /// Shows the player a message, or what the game data has in its place.
    pub(crate) fn tell(&mut self, message: &str) {
        self.players[self.who].message = Some(self.defs.strings.get(message).into());
    }

    /// `P_KillMobj`
    fn kill_mobj(&mut self, source: Option<ThinkerId>, target: ThinkerId) -> Result<(), Stop> {
        let killer = source.and_then(|s| self.thinkers[s].player);
        let mobj = &mut self.thinkers[target];
        mobj.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if mobj.kind != MT_SKULL {
            mobj.flags &= !MF_NOGRAVITY;
        }
        mobj.flags |= MF_CORPSE | MF_DROPOFF;
        mobj.height >>= 2;
        // Alone, the player is credited with every death.
        let credited = killer.or((!self.netgame).then_some(0));
        if let Some(killer) = credited.filter(|_| mobj.flags & MF_COUNTKILL != 0) {
            self.players[killer].killcount += 1;
        }
        let (kind, health, x, y) = (mobj.kind, mobj.health, mobj.x, mobj.y);
        if let Some(victim) = mobj.player {
            mobj.flags &= !MF_SOLID;
            // Who dies by an accident is to blame for it.
            if let Some(killer) = killer.or(source.is_none().then_some(victim)) {
                self.players[killer].frags[victim] += 1;
            }
            self.players[victim].state = PlayerState::Dead;
            self.as_player(victim, Game::drop_weapon)?;
            // Nobody dies on the map.
            if victim == self.console && self.automap.active {
                self.stop_automap()?;
            }
        }

        let info = &self.defs.mobjinfo[kind];
        let state = if health < info.spawnhealth.wrapping_neg() && info.xdeathstate != S_NULL {
            info.xdeathstate
        } else {
            info.deathstate
        };
        self.set_mobj_state(target, state)?;
        let sooner = self.random.p_random() & 3;
        if let Some(mobj) = self.thinkers.mobj_mut(target) {
            mobj.tics = mobj.tics.wrapping_sub(sooner).max(1);
        }

        let item = match kind {
            MT_WOLFSS | MT_POSSESSED => MT_CLIP,
            MT_SHOTGUY => MT_SHOTGUN,
            MT_CHAINGUY => MT_CHAINGUN,
            _ => return Ok(()),
        };
        let item = self.spawn_mobj(x, y, ONFLOORZ, item);
        self.thinkers[item].flags |= MF_DROPPED;
        Ok(())
    }

    /// `P_DamageMobj`: `inflictor` is what did it, a missile for example, and
    /// pushes the target away; `source` is who is to blame.
    pub(crate) fn damage_mobj(
        &mut self,
        target: ThinkerId,
        inflictor: Option<ThinkerId>,
        source: Option<ThinkerId>,
        mut damage: i32,
    ) -> Result<(), Stop> {
        let from = inflictor.map(|i| &self.thinkers[i]);
        let from = from.map(|i| (i.x, i.y, i.z));
        let culprit = source.map(|s| &self.thinkers[s]);
        let culprit = culprit.map(|s| (s.kind, s.player));

        let mobj = &mut self.thinkers[target];
        if mobj.flags & MF_SHOOTABLE == 0 || mobj.health <= 0 {
            return Ok(());
        }
        if mobj.flags & MF_SKULLFLY != 0 {
            (mobj.momx, mobj.momy, mobj.momz) = (0, 0, 0);
        }
        let victim = mobj.player;
        if victim.is_some() && self.skill == SK_BABY {
            damage >>= 1;
        }

        // The chainsaw does not push, so that the victim stays in reach.
        let by_player = culprit.and_then(|(_, player)| player);
        let saw = by_player.is_some_and(|p| self.players[p].readyweapon == WP_CHAINSAW);
        if let Some((x, y, z)) = from.filter(|_| mobj.flags & MF_NOCLIP == 0 && !saw) {
            let mut angle = point_to_angle2(x, y, mobj.x, mobj.y);
            let mass = self.defs.mobjinfo[mobj.kind].mass;
            let push = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100);
            let mut thrust: Fixed = push.wrapping_div(mass);
            // Sometimes one falls forwards.
            if damage < 40
                && damage > mobj.health
                && mobj.z.wrapping_sub(z) > 64 * FRACUNIT
                && self.random.p_random() & 1 != 0
            {
                angle = angle.wrapping_add(ANG180);
                thrust = thrust.wrapping_mul(4);
            }
            let angle = (angle >> ANGLETOFINESHIFT) as usize;
            mobj.momx = mobj.momx.wrapping_add(fixed::mul(thrust, finecosine(angle)));
            mobj.momy = mobj.momy.wrapping_add(fixed::mul(thrust, FINESINE[angle]));
        }

        if let Some(victim) = victim {
            let player = &mut self.players[victim];
            // The end of the first episode does not kill.
            let sector = self.level.subsectors[mobj.subsector].sector;
            if self.level.sectors[sector].special == 11 && damage >= mobj.health {
                damage = mobj.health - 1;
            }
            let safe = player.cheats & CF_GODMODE != 0 || player.powers[PW_INVULNERABILITY] != 0;
            if damage < 1000 && safe {
                return Ok(());
            }
            if player.armortype != 0 {
                let mut saved = damage / if player.armortype == 1 { 3 } else { 2 };
                if player.armorpoints <= saved {
                    // It is used up.
                    saved = player.armorpoints;
                    player.armortype = 0;
                }
                player.armorpoints -= saved;
                damage -= saved;
            }
            player.health = player.health.wrapping_sub(damage).max(0);
            player.attacker = source;
            player.damagecount = player.damagecount.wrapping_add(damage).min(100);
        }

        mobj.health = mobj.health.wrapping_sub(damage);
        if mobj.health <= 0 {
            return self.kill_mobj(source, target);
        }

        let kind = mobj.kind;
        let info = &self.defs.mobjinfo[kind];
        let (painchance, painstate) = (info.painchance, info.painstate);
        let (spawnstate, seestate) = (info.spawnstate, info.seestate);
        if self.random.p_random() < painchance && mobj.flags & MF_SKULLFLY == 0 {
            mobj.flags |= MF_JUSTHIT;
            self.set_mobj_state(target, painstate)?;
        }
        let Some(mobj) = self.thinkers.mobj_mut(target) else {
            return Ok(());
        };
        mobj.reactiontime = 0;
        let Some((culprit, _)) = culprit else {
            return Ok(());
        };
        let free = mobj.threshold == 0 || kind == MT_VILE;
        if free && source != Some(target) && culprit != MT_VILE {
            // From now on it is after the one who did it.
            mobj.target = source;
            mobj.threshold = BASETHRESHOLD;
            if mobj.state == spawnstate && seestate != S_NULL {
                self.set_mobj_state(target, seestate)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    fn start() -> (Game, ThinkerId) {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        let id = g.player_mo();
        (g, id)
    }

    /// Lets the player touch a new thing of this kind. Whether it is gone.
    fn touch(g: &mut Game, kind: usize) -> bool {
        let mo = g.player_mo();
        let item = g.spawn_mobj(0, 0, ONFLOORZ, kind);
        g.touch_special_thing(item, mo).unwrap();
        g.thinkers.mobj(item).is_none()
    }

    #[test]
    fn only_what_is_of_use_is_picked_up() {
        let (mut g, _) = start();
        assert!(!touch(&mut g, MT_MISC11));
        g.set_health(20);
        // A medikit, whose special message never comes.
        assert!(touch(&mut g, MT_MISC11));
        let message = g.players[g.who].message.take();
        assert_eq!(message.as_deref(), Some(GOTMEDIKIT));
        assert_eq!((g.players[g.who].health, g.players[g.who].bonuscount), (45, BONUSADD));
    }

    #[test]
    fn a_weapon_brings_ammunition_and_comes_up() {
        let (mut g, _) = start();
        assert!(touch(&mut g, MT_SHOTGUN));
        assert_eq!(g.players[g.who].pendingweapon, WP_SHOTGUN);
        assert_eq!(g.players[g.who].ammo[AM_SHELL as usize], 8);
        // A second one is worth its shells.
        assert!(touch(&mut g, MT_SHOTGUN));
        assert_eq!(g.players[g.who].ammo[AM_SHELL as usize], 16);
        g.players[g.who].ammo = g.players[g.who].maxammo;
        assert!(!touch(&mut g, MT_SHOTGUN));
    }

    #[test]
    fn armor_takes_its_part_until_it_is_used_up() {
        let (mut g, id) = start();
        g.players[g.who].give_armor(1);
        g.players[g.who].armorpoints = 15;
        g.damage_mobj(id, None, None, 30).unwrap();
        assert_eq!((g.players[g.who].health, g.players[g.who].armorpoints), (80, 5));
        g.damage_mobj(id, None, None, 30).unwrap();
        let p = &g.players[g.who];
        assert_eq!((p.health, p.armorpoints, p.armortype), (55, 0, 0));
        g.damage_mobj(id, None, None, 60).unwrap();
        assert_eq!((g.players[g.who].health, g.players[g.who].state), (0, PlayerState::Dead));
        // The thing that is played knows how dead it is.
        assert_eq!(g.thinkers[id].health, -5);
    }
}
