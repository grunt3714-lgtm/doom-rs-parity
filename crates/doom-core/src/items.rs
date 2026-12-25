//! Weapons and ammunition (`d_items.c`, the tables in `p_inter.c`). These are
//! the values before the game data's patch; use the copy in `defs::Defs`.

use crate::info::*;

// Weapon numbers.
pub const WP_FIST: usize = 0;
pub const WP_PISTOL: usize = 1;
pub const WP_SHOTGUN: usize = 2;
pub const WP_CHAINGUN: usize = 3;
pub const WP_MISSILE: usize = 4;
pub const WP_PLASMA: usize = 5;
pub const WP_BFG: usize = 6;
pub const WP_CHAINSAW: usize = 7;
pub const WP_SUPERSHOTGUN: usize = 8;
pub const NUMWEAPONS: usize = 9;
/// No weapon change is pending.
pub const WP_NOCHANGE: usize = 10;

// Kinds of ammunition. `i32`, because a patch can put any number in the table.
pub const AM_CLIP: i32 = 0;
pub const AM_SHELL: i32 = 1;
pub const AM_CELL: i32 = 2;
pub const AM_MISL: i32 = 3;
pub const NUMAMMO: usize = 4;
/// For the fist and the chainsaw.
pub const AM_NOAMMO: i32 = 5;

// Power-ups (`powertype_t`).
pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const NUMPOWERS: usize = 6;

/// The pictures in front of the player: the weapon, then its flash.
pub const NUMPSPRITES: usize = 2;

/// `weaponinfo_t`: the ammunition and the first state of each animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeaponInfo {
    pub ammo: i32,
    pub upstate: i32,
    pub downstate: i32,
    pub readystate: i32,
    pub atkstate: i32,
    pub flashstate: i32,
}

const fn w(ammo: i32, up: i32, down: i32, ready: i32, atk: i32, flash: i32) -> WeaponInfo {
    WeaponInfo {
        ammo,
        upstate: up,
        downstate: down,
        readystate: ready,
        atkstate: atk,
        flashstate: flash,
    }
}

#[rustfmt::skip]
pub const WEAPONINFO: [WeaponInfo; NUMWEAPONS] = [
    w(AM_NOAMMO, S_PUNCHUP, S_PUNCHDOWN, S_PUNCH, S_PUNCH1, S_NULL),
    w(AM_CLIP, S_PISTOLUP, S_PISTOLDOWN, S_PISTOL, S_PISTOL1, S_PISTOLFLASH),
    w(AM_SHELL, S_SGUNUP, S_SGUNDOWN, S_SGUN, S_SGUN1, S_SGUNFLASH1),
    w(AM_CLIP, S_CHAINUP, S_CHAINDOWN, S_CHAIN, S_CHAIN1, S_CHAINFLASH1),
    w(AM_MISL, S_MISSILEUP, S_MISSILEDOWN, S_MISSILE, S_MISSILE1, S_MISSILEFLASH1),
    w(AM_CELL, S_PLASMAUP, S_PLASMADOWN, S_PLASMA, S_PLASMA1, S_PLASMAFLASH1),
    w(AM_CELL, S_BFGUP, S_BFGDOWN, S_BFG, S_BFG1, S_BFGFLASH1),
    w(AM_NOAMMO, S_SAWUP, S_SAWDOWN, S_SAW, S_SAW1, S_NULL),
    w(AM_SHELL, S_DSGUNUP, S_DSGUNDOWN, S_DSGUN, S_DSGUN1, S_DSGUNFLASH1),
];

/// The most a player can carry, without a backpack (`maxammo`).
pub const MAXAMMO: [i32; NUMAMMO] = [200, 50, 300, 50];
/// What one clip holds (`clipammo`).
pub const CLIPAMMO: [i32; NUMAMMO] = [10, 4, 20, 1];
