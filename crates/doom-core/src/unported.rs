//! Functions that ported code calls and that are not ported yet. Each stops
//! the game with its name, so that a run which needs one never passes for a
//! result. Porting a function means taking it out of here.

use crate::{
    game::Game,
    stop::Stop,
    thinker::ThinkerId,
};

/// What a sound comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundOrigin {
    Thing(ThinkerId),
    /// The middle of a sector (`sector_t::soundorg`).
    Sector(usize),
    /// Heard at full volume.
    Nowhere,
}

impl Game {
    /// `S_StartSound`. Silent, but not an error: nothing in the state of the
    /// game depends on it.
    pub(crate) fn start_sound(&mut self, _origin: SoundOrigin, _sfx: i32) {}

    /// `S_StopSound`. Like `start_sound`.
    pub(crate) fn stop_sound(&mut self, _origin: SoundOrigin) {}

    /// `P_FireWeapon` (`p_pspr.c`)
    pub(crate) fn fire_weapon(&mut self) -> Result<(), Stop> {
        Stop::unported("P_FireWeapon")
    }

    /// The part of `P_CheckSight` (`p_sight.c`) after the REJECT table: is the
    /// line between the two free?
    pub(crate) fn line_of_sight(
        &mut self,
        _from: ThinkerId,
        _to: ThinkerId,
    ) -> Result<bool, Stop> {
        Stop::unported("P_CheckSight")
    }
}
