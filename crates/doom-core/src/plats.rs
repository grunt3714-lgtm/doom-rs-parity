//! Lifts (`p_plats.c`). Those that no line in the game data asks for are not
//! ported yet, nor is stopping them.

use crate::{
    fixed::{Fixed, FRACUNIT},
    floors::{Plane, Step},
    game::{Game, TICRATE},
    sounds::{SFX_PSTART, SFX_PSTOP, SFX_STNMOV},
    stop::Stop,
    thinker::{Thinker, ThinkerId},
    unported::SoundOrigin,
};

const PLATSPEED: Fixed = FRACUNIT;
/// How long a lift waits.
const PLATWAIT: i32 = 3 * TICRATE;
/// `MAXPLATS`: one more at the same time is a fatal error.
pub const MAXPLATS: usize = 30;

/// `plat_e`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatStatus {
    Up,
    Down,
    Waiting,
}

/// `plattype_e`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatKind {
    PerpetualRaise,
    DownWaitUpStay,
    /// A floor that goes up once and looks like the one in front of the line.
    RaiseToNearestAndChange,
    /// Fast.
    BlazeDownWaitUpStay,
}

/// `plat_t`. No lift that is ported crushes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plat {
    pub sector: usize,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: PlatStatus,
    pub kind: PlatKind,
}

impl Game {
    /// `T_PlatRaise`. Whether it is done.
    pub(crate) fn plat_raise(&mut self, id: ThinkerId, plat: &mut Plat) -> Result<bool, Stop> {
        let origin = SoundOrigin::Sector(plat.sector);
        match plat.status {
            PlatStatus::Up => {
                let step =
                    self.move_plane(plat.sector, plat.speed, plat.high, 0, Plane::Floor, 1)?;
                let once = plat.kind == PlatKind::RaiseToNearestAndChange;
                if once && self.leveltime & 7 == 0 {
                    self.start_sound(origin, SFX_STNMOV);
                }
                match step {
                    Step::Ok => {}
                    Step::Crushed => {
                        plat.count = plat.wait;
                        plat.status = PlatStatus::Down;
                        self.start_sound(origin, SFX_PSTART);
                    }
                    Step::PastDest => {
                        plat.count = plat.wait;
                        plat.status = PlatStatus::Waiting;
                        self.start_sound(origin, SFX_PSTOP);
                        if plat.kind != PlatKind::PerpetualRaise {
                            self.remove_active_plat(id, plat.sector)?;
                            return Ok(true);
                        }
                    }
                }
            }
            PlatStatus::Down => {
                let step =
                    self.move_plane(plat.sector, plat.speed, plat.low, 0, Plane::Floor, -1)?;
                if step == Step::PastDest {
                    plat.count = plat.wait;
                    plat.status = PlatStatus::Waiting;
                    self.start_sound(origin, SFX_PSTOP);
                }
            }
            PlatStatus::Waiting => {
                plat.count = plat.count.wrapping_sub(1);
                if plat.count == 0 {
                    let at_bottom = self.level.sectors[plat.sector].floorheight == plat.low;
                    plat.status = if at_bottom {
                        PlatStatus::Up
                    } else {
                        PlatStatus::Down
                    };
                    self.start_sound(origin, SFX_PSTART);
                }
            }
        }
        Ok(false)
    }

    /// `EV_DoPlat`: whether any lift starts.
    pub(crate) fn do_plat(&mut self, line: usize, kind: PlatKind) -> Result<bool, Stop> {
        let mut any = false;
        for sector in self.sectors_tagged_by(line) {
            if self.level.sectors[sector].specialdata.is_some() {
                continue;
            }
            any = true;
            let floor = self.level.sectors[sector].floorheight;
            let mut plat = Plat {
                sector,
                speed: PLATSPEED,
                low: 0,
                high: floor,
                wait: PLATWAIT,
                count: 0,
                status: PlatStatus::Down,
                kind,
            };
            let sound = match kind {
                PlatKind::RaiseToNearestAndChange => {
                    plat.speed = PLATSPEED / 2;
                    plat.wait = 0;
                    plat.status = PlatStatus::Up;
                    plat.high = self.level.next_highest_floor(sector)?;
                    let front = self.level.lines[line].frontsector;
                    let floorpic = self.level.sectors[front].floorpic;
                    let s = &mut self.level.sectors[sector];
                    s.floorpic = floorpic;
                    // It does no more harm, either.
                    s.special = 0;
                    SFX_STNMOV
                }
                PlatKind::DownWaitUpStay | PlatKind::BlazeDownWaitUpStay => {
                    let blazing = kind == PlatKind::BlazeDownWaitUpStay;
                    plat.speed = PLATSPEED * if blazing { 8 } else { 4 };
                    plat.low = self.level.lowest_floor_surrounding(sector);
                    SFX_PSTART
                }
                PlatKind::PerpetualRaise => {
                    plat.low = self.level.lowest_floor_surrounding(sector);
                    plat.high = self.level.highest_floor_surrounding(sector).max(floor);
                    if self.random.p_random() & 1 == 0 {
                        plat.status = PlatStatus::Up;
                    }
                    SFX_PSTART
                }
            };
            let id = self.add_mover(sector, Thinker::Plat(plat));
            self.start_sound(SoundOrigin::Sector(sector), sound);
            // `P_AddActivePlat`
            let slot = self.active_plats.iter_mut().find(|p| p.is_none());
            *slot.ok_or_else(|| "P_AddActivePlat: no more plats!".to_string())? = Some(id);
        }
        Ok(any)
    }

    /// `P_RemoveActivePlat`
    fn remove_active_plat(&mut self, id: ThinkerId, sector: usize) -> Result<(), String> {
        let slot = self.active_plats.iter_mut().find(|p| **p == Some(id));
        *slot.ok_or("P_RemoveActivePlat: can't find plat!")? = None;
        self.level.sectors[sector].specialdata = None;
        Ok(())
    }
}
