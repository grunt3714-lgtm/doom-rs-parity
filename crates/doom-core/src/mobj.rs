//! Things: how they come into a level (`P_SpawnMobj`, `P_SpawnMapThing` in
//! `p_mobj.c`) and how they are linked to it (`p_maputl.c`).

use crate::{
    fixed::{Fixed, FRACBITS, FRACUNIT},
    game::{Game, PlayerState, SK_BABY, SK_NIGHTMARE},
    info::*,
    level::MapThing,
    tables::{Angle, ANG45},
    thinker::{Thinker, ThinkerId},
};

/// `ONFLOORZ`: as a height, "on the floor".
pub const ONFLOORZ: Fixed = i32::MIN;
/// `ONCEILINGZ`: as a height, "hanging from the ceiling".
pub const ONCEILINGZ: Fixed = i32::MAX;

/// `VIEWHEIGHT`
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;

const MAXPLAYERS: i32 = 4;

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
    pub player: bool,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<ThinkerId>,
}

impl Game {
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
            lastlook: self.random.p_random() % MAXPLAYERS,
            ..Mobj::default()
        };
        let id = self.thinkers.add(Thinker::Mobj(Box::new(mobj)));
        self.set_thing_position(id);
        id
    }

    /// `P_SpawnMapThing`. An unknown kind is a fatal error.
    pub fn spawn_map_thing(&mut self, thing: MapThing) -> Result<(), String> {
        match thing.kind {
            // Nothing, the player, and starts for more players.
            ..=0 => return Ok(()),
            1 => {
                self.spawn_player(thing);
                return Ok(());
            }
            2..=4 | 11 => return Ok(()),
            _ => {}
        }
        if thing.options & MTF_MULTIPLAYER != 0 {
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

    /// `P_SpawnPlayer`, for the only player. The weapon is not raised yet
    /// (`P_SetupPsprites`).
    fn spawn_player(&mut self, start: MapThing) {
        if self.player.state == PlayerState::Reborn {
            self.player.reborn(&self.defs);
        }
        let (x, y) = position(start);
        let id = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        let player = &mut self.player;
        if let Some(mobj) = self.thinkers.mobj_mut(id) {
            mobj.angle = angle(start);
            mobj.player = true;
            mobj.health = player.health;
        }
        player.mo = Some(id);
        player.state = PlayerState::Live;
        player.refire = 0;
        player.message = None;
        player.damagecount = 0;
        player.bonuscount = 0;
        player.extralight = 0;
        player.fixedcolormap = 0;
        player.viewheight = VIEWHEIGHT;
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
            let next = map.block_at(x, y).and_then(|b| map.links[b].replace(id));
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
                    if let Some(block) = map.block_at(x, y) {
                        map.links[block] = bnext;
                    }
                }
            }
        }
    }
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
