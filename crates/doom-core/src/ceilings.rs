//! Ceilings that move (`p_ceilng.c`). Those that no line in the game data asks
//! for are not ported yet, nor is stopping crushers.

use crate::{
    fixed::{Fixed, FRACUNIT},
    floors::{Plane, Step},
    game::Game,
    sounds::{SFX_PSTOP, SFX_STNMOV},
    stop::Stop,
    thinker::{Thinker, ThinkerId},
    unported::SoundOrigin,
};

const CEILSPEED: Fixed = FRACUNIT;
/// `MAXCEILINGS`: more at the same time are not on the list, and never end.
pub const MAXCEILINGS: usize = 30;

/// `ceiling_e`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CeilingKind {
    LowerToFloor,
    RaiseToHighest,
    CrushAndRaise,
    FastCrushAndRaise,
    SilentCrushAndRaise,
}

/// `ceiling_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ceiling {
    pub kind: CeilingKind,
    pub sector: usize,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: i32,
    /// 1 up, -1 down.
    pub direction: i32,
}

impl Game {
    /// `T_MoveCeiling`. Whether it is done.
    pub(crate) fn move_ceiling(
        &mut self,
        id: ThinkerId,
        ceiling: &mut Ceiling,
    ) -> Result<bool, Stop> {
        let Ceiling {
            kind,
            sector,
            direction,
            ..
        } = *ceiling;
        let (dest, crush) = if direction == 1 {
            (ceiling.topheight, 0)
        } else {
            (ceiling.bottomheight, ceiling.crush)
        };
        let step =
            self.move_plane(sector, ceiling.speed, dest, crush, Plane::Ceiling, direction)?;
        let origin = SoundOrigin::Sector(sector);
        let silent = kind == CeilingKind::SilentCrushAndRaise;
        if self.leveltime & 7 == 0 && !silent {
            self.start_sound(origin, SFX_STNMOV);
        }

        match (step, kind) {
            (Step::PastDest, CeilingKind::LowerToFloor) if direction == -1 => {
                return Ok(self.remove_active_ceiling(id, sector));
            }
            (Step::PastDest, CeilingKind::RaiseToHighest) if direction == 1 => {
                return Ok(self.remove_active_ceiling(id, sector));
            }
            (Step::PastDest, CeilingKind::LowerToFloor | CeilingKind::RaiseToHighest) => {}
            (Step::PastDest, _) => {
                // Crushers turn around.
                if silent {
                    self.start_sound(origin, SFX_PSTOP);
                }
                if direction == -1 && kind != CeilingKind::FastCrushAndRaise {
                    ceiling.speed = CEILSPEED;
                }
                ceiling.direction = -direction;
            }
            (Step::Crushed, CeilingKind::CrushAndRaise | CeilingKind::SilentCrushAndRaise) => {
                // It takes its time with a victim.
                ceiling.speed = CEILSPEED / 8;
            }
            _ => {}
        }
        Ok(false)
    }

    /// `EV_DoCeiling`: whether any ceiling starts to move.
    pub(crate) fn do_ceiling(&mut self, line: usize, kind: CeilingKind) -> bool {
        let mut any = false;
        for sector in self.sectors_tagged_by(line) {
            let s = &self.level.sectors[sector];
            if s.specialdata.is_some() {
                continue;
            }
            any = true;
            let mut ceiling = Ceiling {
                kind,
                sector,
                bottomheight: 0,
                topheight: 0,
                speed: CEILSPEED,
                crush: 0,
                direction: -1,
            };
            match kind {
                CeilingKind::LowerToFloor => ceiling.bottomheight = s.floorheight,
                CeilingKind::RaiseToHighest => {
                    ceiling.topheight = self.level.highest_ceiling_surrounding(sector);
                    ceiling.direction = 1;
                }
                CeilingKind::CrushAndRaise
                | CeilingKind::FastCrushAndRaise
                | CeilingKind::SilentCrushAndRaise => {
                    ceiling.crush = 1;
                    ceiling.topheight = s.ceilingheight;
                    ceiling.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    if kind == CeilingKind::FastCrushAndRaise {
                        ceiling.speed = CEILSPEED * 2;
                    }
                }
            }
            let id = self.add_mover(sector, Thinker::Ceiling(ceiling));
            // `P_AddActiveCeiling`
            if let Some(slot) = self.active_ceilings.iter_mut().find(|c| c.is_none()) {
                *slot = Some(id);
            }
        }
        any
    }

    /// `P_RemoveActiveCeiling`: whether it is on the list, and so can end.
    fn remove_active_ceiling(&mut self, id: ThinkerId, sector: usize) -> bool {
        let slot = self.active_ceilings.iter_mut().find(|c| **c == Some(id));
        let Some(slot) = slot else {
            return false;
        };
        *slot = None;
        self.level.sectors[sector].specialdata = None;
        true
    }
}
