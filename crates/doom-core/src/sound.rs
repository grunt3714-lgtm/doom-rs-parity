//! Starting sounds (`s_sound.c`). Nothing is heard yet: this is only what the
//! picture depends on. Every sound that the player can hear takes a random
//! number for its pitch, and the player's face and the screen melt take theirs
//! from the same sequence.

use crate::{
    fixed::{approx_distance, Fixed, FRACBITS, FRACUNIT},
    game::Game,
    sounds::{SFX_ITEMUP, SFX_TINK},
    thinker::ThinkerId,
};

/// What a sound comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundOrigin {
    Thing(ThinkerId),
    /// The middle of a sector (`sector_t::soundorg`).
    Sector(usize),
    /// A pressed switch that turns back, by its place in the list. The original
    /// takes the address of a pointer for a thing there, and finds the
    /// "position" in the memory behind it.
    Button(usize),
    /// Heard at full volume.
    Nowhere,
}

/// `snd_SfxVolume`, before somebody changes it.
pub const SFX_VOLUME: i32 = 8 * 8;

/// Nothing is heard from farther away.
const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
/// Everything nearer has the full volume.
const S_CLOSE_DIST: Fixed = 200 * FRACUNIT;
const S_ATTENUATOR: i32 = (S_CLIPPING_DIST - S_CLOSE_DIST) >> FRACBITS;

impl Game {
    /// `S_StartSound`
    pub(crate) fn start_sound(&mut self, origin: SoundOrigin, sfx: i32) {
        let info = &self.defs.sfx[sfx as usize];
        if info.link.is_some() && self.sfx_volume + info.volume < 1 {
            return;
        }
        if self.is_audible(origin) && sfx != SFX_ITEMUP && sfx != SFX_TINK {
            // The chainsaw's sounds use fewer bits of it.
            self.random.m_random();
        }
    }

    /// `S_StopSound`. There is nothing to stop yet.
    pub(crate) fn stop_sound(&mut self, _origin: SoundOrigin) {}

    /// Whether `S_AdjustSoundParams` leaves any volume. The player's own
    /// sounds do not go through it.
    fn is_audible(&self, origin: SoundOrigin) -> bool {
        let (x, y) = match origin {
            SoundOrigin::Nowhere => return true,
            SoundOrigin::Thing(id) if self.player.mo == Some(id) => return true,
            SoundOrigin::Thing(id) => {
                let mo = &self.thinkers[id];
                (mo.x, mo.y)
            }
            SoundOrigin::Sector(sector) => self.level.sectors[sector].soundorg,
            // Where a thing has its `x`, the next switch has its timer, and
            // where it has its `y` there is nothing.
            SoundOrigin::Button(i) => {
                let next = self.buttons.get(i + 1).copied().flatten();
                (next.map_or(0, |b| b.timer), 0)
            }
        };
        let listener = &self.thinkers[self.player_mo()];
        let distance = approx_distance(listener.x.wrapping_sub(x), listener.y.wrapping_sub(y));
        // The last level of an episode is heard everywhere.
        let everywhere = self.map == 8;
        if distance < S_CLOSE_DIST {
            return self.sfx_volume > 0;
        }
        if !everywhere && distance > S_CLIPPING_DIST {
            return false;
        }
        let near = (S_CLIPPING_DIST - distance.min(S_CLIPPING_DIST)) >> FRACBITS;
        let least = if everywhere { 15 } else { 0 };
        least + (self.sfx_volume - least) * near / S_ATTENUATOR > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::tests::{room, PLAYER},
        random::Random,
        sounds::{SFX_CHGUN, SFX_OOF},
    };

    #[test]
    fn only_audible_sounds_take_a_random_number() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        // How many numbers a sound took.
        let mut taken = |volume: i32, x: Fixed, map: i32, origin, sfx| {
            g.sfx_volume = volume;
            g.level.sectors[0].soundorg = (x * FRACUNIT, 64 * FRACUNIT);
            g.map = map;
            g.random = Random::default();
            g.start_sound(origin, sfx);
            let next = g.random.m_random();
            let mut fresh = Random::default();
            (0..3).position(|_| fresh.m_random() == next).unwrap()
        };
        let sector = SoundOrigin::Sector(0);
        assert_eq!(taken(64, 64, 1, sector, SFX_OOF), 1);
        assert_eq!(taken(64, 64 + 1184, 1, sector, SFX_OOF), 1);
        // Volume 0 comes before the clipping distance.
        assert_eq!(taken(64, 64 + 1185, 1, sector, SFX_OOF), 0);
        assert_eq!(taken(64, 64 + 9000, 1, sector, SFX_OOF), 0);
        assert_eq!(taken(64, 64 + 9000, 8, sector, SFX_OOF), 1);
        assert_eq!(taken(64, 64, 1, SoundOrigin::Nowhere, SFX_OOF), 1);
        assert_eq!(taken(64, 64, 1, SoundOrigin::Nowhere, SFX_ITEMUP), 0);
        // The switch counts as being at (0, 0), wherever it is.
        assert_eq!(taken(64, 64 + 9000, 1, SoundOrigin::Button(15), SFX_OOF), 1);
        // Without volume, only what does not come from a place, and what is far
        // away on the last level.
        assert_eq!(taken(0, 64, 1, sector, SFX_OOF), 0);
        assert_eq!(taken(0, 64, 8, sector, SFX_OOF), 0);
        assert_eq!(taken(0, 64 + 9000, 8, sector, SFX_OOF), 1);
        assert_eq!(taken(0, 64, 1, SoundOrigin::Nowhere, SFX_OOF), 1);
        // The chaingun borrows the sound of the pistol, and gives up earlier.
        assert_eq!(taken(0, 64, 1, SoundOrigin::Nowhere, SFX_CHGUN), 0);
        assert_eq!(taken(8, 64, 1, SoundOrigin::Nowhere, SFX_CHGUN), 1);
    }
}
