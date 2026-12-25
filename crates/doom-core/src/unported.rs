//! Functions that ported code calls and that are not ported yet. Porting a
//! function means taking it out of here.

use crate::{game::Game, thinker::ThinkerId};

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
}
