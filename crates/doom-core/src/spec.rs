//! What the special sectors and lines of a level set going when it starts
//! (`P_SpawnSpecials` in `p_spec.c`, and the spawners in `p_lights.c` and
//! `p_doors.c`).

use crate::{
    fixed::{Fixed, FRACUNIT},
    game::{Game, TICRATE},
    thinker::Thinker,
};

const STROBEBRIGHT: i32 = 5;
const FASTDARK: i32 = 15;
const SLOWDARK: i32 = 35;

const VDOORSPEED: Fixed = 2 * FRACUNIT;
const VDOORWAIT: i32 = 150;

/// The most scrolling walls (`MAXLINEANIMS`).
const MAXLINEANIMS: usize = 64;

/// `lightflash_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

/// `strobe_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

/// `glow_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    /// 1 is brighter, -1 darker.
    pub direction: i32,
}

/// `fireflicker_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

/// `vldoor_e`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorKind {
    Normal,
    Close30ThenOpen,
    Close,
    Open,
    RaiseIn5Mins,
    BlazeRaise,
    BlazeOpen,
    BlazeClose,
}

/// `vldoor_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Door {
    pub kind: DoorKind,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    /// 1 up, 0 waiting at the top, -1 down, 2 waiting to start.
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

impl Game {
    /// `P_SpawnSpecials`. Too many scrolling walls are a fatal error.
    pub(crate) fn spawn_specials(&mut self) -> Result<(), String> {
        for sector in 0..self.level.sectors.len() {
            match self.level.sectors[sector].special {
                1 => self.spawn_light_flash(sector),
                2 => self.spawn_strobe(sector, FASTDARK, false),
                3 => self.spawn_strobe(sector, SLOWDARK, false),
                4 => {
                    self.spawn_strobe(sector, FASTDARK, false);
                    // It also hurts.
                    self.level.sectors[sector].special = 4;
                }
                8 => self.spawn_glow(sector),
                9 => self.total_secret += 1,
                10 => self.spawn_door(Door {
                    kind: DoorKind::Normal,
                    sector,
                    topheight: 0,
                    speed: VDOORSPEED,
                    direction: 0,
                    topwait: 0,
                    topcountdown: 30 * TICRATE,
                }),
                12 => self.spawn_strobe(sector, SLOWDARK, true),
                13 => self.spawn_strobe(sector, FASTDARK, true),
                14 => {
                    let ceiling = self.level.lowest_ceiling_surrounding(sector);
                    self.spawn_door(Door {
                        kind: DoorKind::RaiseIn5Mins,
                        sector,
                        topheight: ceiling.wrapping_sub(4 * FRACUNIT),
                        speed: VDOORSPEED,
                        direction: 2,
                        topwait: VDOORWAIT,
                        topcountdown: 5 * 60 * TICRATE,
                    });
                }
                17 => self.spawn_fire_flicker(sector),
                _ => {}
            }
        }
        let lines = self.level.lines.iter().enumerate();
        self.scrolling_lines = lines
            .filter(|(_, l)| l.special == 48)
            .map(|(i, _)| i)
            .collect();
        if self.scrolling_lines.len() > MAXLINEANIMS {
            return Err("Too many scrolling wall linedefs".into());
        }
        Ok(())
    }

    /// The light of a sector and the least light around it, and its special
    /// is used up.
    fn take_light(&mut self, sector: usize) -> (i32, i32) {
        self.level.sectors[sector].special = 0;
        let max = self.level.sectors[sector].lightlevel.into();
        (max, self.level.min_surrounding_light(sector, max))
    }

    /// `P_SpawnLightFlash`
    fn spawn_light_flash(&mut self, sector: usize) {
        let (maxlight, minlight) = self.take_light(sector);
        let maxtime = 64;
        self.thinkers.add(Thinker::LightFlash(LightFlash {
            sector,
            count: (self.random.p_random() & maxtime) + 1,
            maxlight,
            minlight,
            maxtime,
            mintime: 7,
        }));
    }

    /// `P_SpawnStrobeFlash`
    pub(crate) fn spawn_strobe(&mut self, sector: usize, darktime: i32, in_sync: bool) {
        let (maxlight, minlight) = self.take_light(sector);
        let count = if in_sync {
            1
        } else {
            (self.random.p_random() & 7) + 1
        };
        self.thinkers.add(Thinker::Strobe(Strobe {
            sector,
            count,
            minlight: if minlight == maxlight { 0 } else { minlight },
            maxlight,
            darktime,
            brighttime: STROBEBRIGHT,
        }));
    }

    /// `P_SpawnGlowingLight`
    fn spawn_glow(&mut self, sector: usize) {
        let (maxlight, minlight) = self.take_light(sector);
        self.thinkers.add(Thinker::Glow(Glow {
            sector,
            minlight,
            maxlight,
            direction: -1,
        }));
    }

    /// `P_SpawnFireFlicker`
    fn spawn_fire_flicker(&mut self, sector: usize) {
        let (maxlight, minlight) = self.take_light(sector);
        self.thinkers.add(Thinker::FireFlicker(FireFlicker {
            sector,
            count: 4,
            maxlight,
            minlight: minlight + 16,
        }));
    }

    /// `P_SpawnDoorCloseIn30` and `P_SpawnDoorRaiseIn5Mins`
    fn spawn_door(&mut self, door: Door) {
        let sector = door.sector;
        let id = self.thinkers.add(Thinker::Door(door));
        let sector = &mut self.level.sectors[sector];
        sector.specialdata = Some(id);
        sector.special = 0;
    }
}
