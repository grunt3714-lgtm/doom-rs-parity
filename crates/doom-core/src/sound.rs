//! Which sounds are heard, and how loud and from where (`s_sound.c`), and the
//! music of each level. What they sound like is in `mixer` and `oplmusic`.

use crate::{
    fixed::{self, approx_distance, Fixed, FRACBITS, FRACUNIT},
    game::{Game, GameMode},
    mixer::Mixer,
    oplmusic::Music,
    sounds::*,
    stop::Stop,
    tables::{point_to_angle2, ANGLETOFINESHIFT, FINESINE},
    thinker::ThinkerId,
};
use std::fmt;

/// `snd_channels`: how many effects can play at the same time.
const CHANNELS: usize = 8;

/// `S_CLIPPING_DIST`: what is farther away is not heard.
const CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
/// `S_CLOSE_DIST`: what is nearer has full volume.
const CLOSE_DIST: Fixed = 200 * FRACUNIT;
/// `S_ATTENUATOR`: the range in between.
const ATTENUATOR: i32 = (CLIPPING_DIST - CLOSE_DIST) / FRACUNIT;
/// `S_STEREO_SWING`
const STEREO_SWING: Fixed = 96 * FRACUNIT;
/// `NORM_SEP`: in the middle.
const NORM_SEP: i32 = 128;

/// The volumes of effects and music that the game starts with: 8 of 15, in
/// steps of 8.
pub const START_VOLUME: i32 = 8 * 8;

/// The music of the fourth episode, which has none of its own.
const EPISODE_4_MUSIC: [usize; 9] = [
    MUS_E3M4, MUS_E3M2, MUS_E3M3, MUS_E1M5, MUS_E2M7, MUS_E2M4, MUS_E2M6, MUS_E2M5, MUS_E1M9,
];

/// What a sound comes from. Only one sound comes from each at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundOrigin {
    Thing(ThinkerId),
    /// The middle of a sector (`sector_t::soundorg`).
    Sector(usize),
    /// A place in `Game::buttons`, when its switch turns back. The original
    /// takes the address of the pointer to the sound's origin for the origin.
    /// There it finds the timer of the next button as x, and 0 as y, so the
    /// sound comes from the middle of the map, wherever the switch is.
    Button(usize),
    /// Heard at full volume.
    Nowhere,
}

/// `channel_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Channel {
    sfx: usize,
    origin: SoundOrigin,
    /// What `Mixer::start` returned.
    handle: i32,
}

/// Where a player hears from, and which way they look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Listener {
    x: Fixed,
    y: Fixed,
    angle: u32,
}

/// The variables of `s_sound.c`, with what plays the sounds.
#[derive(Default)]
pub struct Sound {
    pub mixer: Mixer,
    /// Without it music is chosen, but not played.
    pub music: Option<Music>,
    channels: [Option<Channel>; CHANNELS],
    /// `mus_playing`
    song: Option<usize>,
    /// `mus_paused`
    paused: bool,
    /// Where the listening player was when the last level ended. While a level
    /// is loaded, the player's thing in the original is still the freed one of
    /// the last level, until the player is put into the new one.
    left: Option<Listener>,
    /// The fatal error of a sound that the game data lacks.
    error: Option<Stop>,
}

impl fmt::Debug for Sound {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut f = f.debug_struct("Sound");
        f.field("channels", &self.channels).field("song", &self.song);
        f.field("paused", &self.paused).finish_non_exhaustive()
    }
}

impl Sound {
    /// `S_StopChannel`
    fn stop_channel(&mut self, channel: usize) {
        if let Some(c) = self.channels[channel].take() {
            self.mixer.stop(c.handle);
        }
    }

    /// `S_StopSound`
    fn stop(&mut self, origin: SoundOrigin) {
        let from_there = |c: &Option<Channel>| c.is_some_and(|c| c.origin == origin);
        if let Some(channel) = self.channels.iter().position(from_there) {
            self.stop_channel(channel);
        }
    }

    /// `S_GetChannel`, after `stop`: a channel for an effect with this
    /// priority. If all are in use, the first with an effect that is no more
    /// important is taken from it.
    fn free_channel(&mut self, priority: i32, priority_of: impl Fn(usize) -> i32) -> Option<usize> {
        if let Some(channel) = self.channels.iter().position(Option::is_none) {
            return Some(channel);
        }
        let gives_way = |c: &Option<Channel>| c.is_some_and(|c| priority_of(c.sfx) >= priority);
        let channel = self.channels.iter().position(gives_way)?;
        self.stop_channel(channel);
        Some(channel)
    }

    /// `S_StopMusic`
    fn stop_music(&mut self) {
        if self.song.take().is_none() {
            return;
        }
        if let Some(music) = &mut self.music {
            if self.paused {
                music.resume();
            }
            music.stop_song();
        }
    }

    /// `S_PauseSound`: only the music stops.
    pub(crate) fn pause(&mut self) {
        if self.song.is_some() && !self.paused {
            self.paused = true;
            if let Some(music) = &mut self.music {
                music.pause();
            }
        }
    }

    /// `S_ResumeSound`
    pub(crate) fn resume(&mut self) {
        if self.song.is_some() && self.paused {
            self.paused = false;
            if let Some(music) = &mut self.music {
                music.resume();
            }
        }
    }

    /// `S_SetMusicVolume`: 0 to 120.
    pub(crate) fn set_music_volume(&mut self, volume: i32) {
        if let Some(music) = &mut self.music {
            music.set_volume(volume as u8);
        }
    }

    /// Writes the samples of the next frame to `out`: left, right, left...
    pub fn mix(&mut self, out: &mut [i16]) {
        self.mixer.mix(out);
        if let Some(music) = &mut self.music {
            music.mix(out);
        }
    }

    fn fail(&mut self, message: String) {
        self.error.get_or_insert(Stop::Fatal(message));
    }

    /// The fatal error of a sound since the last call. The original ends at
    /// once; nobody can tell, as long as this is asked before the next frame.
    pub(crate) fn check(&mut self) -> Result<(), Stop> {
        self.error.take().map_or(Ok(()), Err)
    }
}

impl Game {
    /// Loads what music needs, and plays it from now on (`I_OPL_InitMusic`).
    pub fn play_music(&mut self) -> Result<(), String> {
        let mut music = Music::new(&self.wad.lump_by_name("GENMIDI")?);
        music.set_volume(START_VOLUME as u8);
        self.sound.music = Some(music);
        Ok(())
    }

    /// `S_Start`: a level starts. Its sounds stop, and its music starts.
    pub(crate) fn start_level_sound(&mut self) {
        (0..CHANNELS).for_each(|channel| self.sound.stop_channel(channel));
        self.sound.left = self.listener();
        // Music that goes on stays silent if it was. This never happens.
        self.sound.paused = false;

        self.change_music(self.level_music(), true);
    }

    /// The music of the level. An odd `-episode` or `-warp` gives an episode
    /// below 1, and with it a number that no music has. Those below 0 become
    /// `MUS_NONE`, which is as fatal.
    fn level_music(&self) -> usize {
        let number = match (self.mode, self.episode) {
            (GameMode::Commercial, _) => (MUS_RUNNIN as i32 - 1).wrapping_add(self.map),
            (_, episode @ ..=3) => MUS_E1M1 as i32 + (episode - 1) * 9 + self.map - 1,
            _ => EPISODE_4_MUSIC[self.map as usize - 1] as i32,
        };
        usize::try_from(number).unwrap_or(MUS_NONE)
    }

    /// `S_ChangeMusic`. The same music goes on.
    pub(crate) fn change_music(&mut self, mut music: usize, looping: bool) {
        // The title music has a version for the FM chip.
        if music == MUS_INTRO && self.wad.check_num_for_name("D_INTROA").is_some() {
            music = MUS_INTROA;
        }
        if self.sound.song == Some(music) {
            return;
        }
        self.sound.stop_music();

        let lump = match S_MUSIC.get(music) {
            None | Some(&"") => Err(format!("Bad music number {music}")),
            Some(name) => {
                let name = format!("d_{}", self.defs.strings.get(name));
                self.wad.lump_by_name(&name)
            }
        };
        let lump = match lump {
            Ok(lump) => lump,
            Err(message) => return self.sound.fail(message),
        };
        if let Some(player) = &mut self.sound.music {
            if let Some(song) = player.register_song(&lump) {
                player.play_song(song, looping);
            }
        }
        self.sound.song = Some(music);
    }

    /// `S_StopSound`
    pub(crate) fn stop_sound(&mut self, origin: SoundOrigin) {
        self.sound.stop(origin);
    }

    /// `S_StartSound`
    pub(crate) fn start_sound(&mut self, origin: SoundOrigin, sfx: i32) {
        let sfx = sfx as usize;
        let Some(info) = self.defs.sfx.get(sfx).filter(|_| sfx > 0) else {
            return self.sound.fail(format!("Bad sfx #: {sfx}"));
        };
        let priority = info.priority;
        let Some(volume) = self.effect_volume(sfx) else {
            return;
        };
        let Some((volume, mut sep)) = self.heard_from(origin, volume) else {
            return;
        };
        if self.place_of(origin) == self.listener().map(|l| (l.x, l.y)) {
            sep = NORM_SEP;
        }

        // The pitch changes nothing, see `mixer`, but the random number is
        // taken.
        if !matches!(sfx as i32, SFX_ITEMUP | SFX_TINK) {
            self.random.m_random();
        }

        self.sound.stop(origin);
        let priority_of = |sfx: usize| self.defs.sfx[sfx].priority;
        let Some(channel) = self.sound.free_channel(priority, priority_of) else {
            return;
        };
        let started =
            self.sound.mixer.start(&self.wad, &self.defs, sfx, channel as i32, volume, sep);
        let handle = match started {
            Ok(handle) => handle,
            Err(message) => return self.sound.fail(message),
        };
        self.sound.channels[channel] = Some(Channel {
            sfx,
            origin,
            handle,
        });
    }

    /// `S_UpdateSounds`: once in a frame, after the tic. What moves, or what
    /// the player moves away from, changes its volume and direction.
    pub(crate) fn update_sounds(&mut self) {
        for channel in 0..CHANNELS {
            let Some(c) = self.sound.channels[channel] else {
                continue;
            };
            let heard = if self.sound.mixer.is_playing(c.handle) {
                let volume = self.effect_volume(c.sfx);
                volume.and_then(|volume| self.heard_from(c.origin, volume))
            } else {
                None
            };
            match heard {
                None => self.sound.stop_channel(channel),
                // These stay as they are.
                Some(_) if self.is_listener(c.origin) => {}
                Some((volume, sep)) => self.sound.mixer.update_params(c.handle, volume, sep),
            }
        }
    }

    /// The volume of an effect next to the player. `None` is silent.
    fn effect_volume(&self, sfx: usize) -> Option<i32> {
        let info = &self.defs.sfx[sfx];
        if info.link.is_none() {
            return Some(self.sfx_volume);
        }
        let volume = self.sfx_volume.wrapping_add(info.volume);
        (volume >= 1).then_some(volume.min(self.sfx_volume))
    }

    fn place(&self, id: ThinkerId) -> (Fixed, Fixed) {
        (self.thinkers[id].x, self.thinkers[id].y)
    }

    /// Where a sound comes from.
    fn place_of(&self, origin: SoundOrigin) -> Option<(Fixed, Fixed)> {
        Some(match origin {
            SoundOrigin::Thing(id) => self.place(id),
            SoundOrigin::Sector(sector) => self.level.sectors[sector].soundorg,
            SoundOrigin::Button(slot) => {
                let next = self.buttons.get(slot + 1).copied().flatten();
                (next.map_or(0, |b| b.timer), 0)
            }
            SoundOrigin::Nowhere => return None,
        })
    }

    /// Where the player at this screen hears from.
    fn listener(&self) -> Option<Listener> {
        let Some(mo) = self.players[self.console].mo else {
            return self.sound.left;
        };
        let mobj = &self.thinkers[mo];
        Some(Listener {
            x: mobj.x,
            y: mobj.y,
            angle: mobj.angle,
        })
    }

    /// Whether a sound is the player's own, or comes from nowhere.
    fn is_listener(&self, origin: SoundOrigin) -> bool {
        match origin {
            SoundOrigin::Nowhere => true,
            SoundOrigin::Thing(id) => self.players[self.console].mo == Some(id),
            _ => false,
        }
    }

    /// `S_AdjustSoundParams` and what is around it: volume and separation of a
    /// sound where the player is, or `None` if it is too far away.
    fn heard_from(&self, origin: SoundOrigin, volume: i32) -> Option<(i32, i32)> {
        if self.is_listener(origin) {
            return Some((volume, NORM_SEP));
        }
        let (x, y) = self.place_of(origin)?;
        let listener = self.listener()?;
        let distance = approx_distance(listener.x.wrapping_sub(x), listener.y.wrapping_sub(y));
        // On the eighth level of every episode everything is heard.
        let everything = self.map == 8;
        if !everything && distance > CLIPPING_DIST {
            return None;
        }

        let angle = point_to_angle2(listener.x, listener.y, x, y);
        let angle = if angle > listener.angle {
            angle.wrapping_sub(listener.angle)
        } else {
            // One less than it should be.
            angle.wrapping_add(u32::MAX - listener.angle)
        };
        let side = fixed::mul(STEREO_SWING, FINESINE[(angle >> ANGLETOFINESHIFT) as usize]);
        let sep = NORM_SEP - (side >> FRACBITS);

        // The full volume counts here, not that of the effect.
        let left = CLIPPING_DIST.wrapping_sub(distance.min(CLIPPING_DIST)) >> FRACBITS;
        let volume = if distance < CLOSE_DIST {
            self.sfx_volume
        } else if everything {
            15 + (self.sfx_volume - 15) * left / ATTENUATOR
        } else {
            self.sfx_volume * left / ATTENUATOR
        };
        (volume > 0).then_some((volume, sep))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{
        game::tests::{room, PLAYER},
        info::MT_TROOP,
        spec::{Button, ButtonPart},
        wad::Wad,
    };

    /// The effect that a game without sounds in its data has just asked for:
    /// the name of the lump, without "ds".
    pub(crate) fn asked_for(g: &mut Game) -> Option<String> {
        let Err(Stop::Fatal(message)) = g.sound.check() else {
            return None;
        };
        let name = message.strip_prefix("lump ds")?.strip_suffix(" not found")?;
        Some(name.to_owned())
    }

    /// The music, and whether it starts again after its end.
    pub(crate) fn playing(g: &Game) -> Option<(usize, bool)> {
        Some((g.sound.song?, g.sound.music.as_ref()?.is_looping()?))
    }

    /// A game with the data and the music of this file in `wads/`.
    pub(crate) fn with_music(iwad: &str) -> Game {
        let path = format!("{}/../../wads/{iwad}.wad", env!("CARGO_MANIFEST_DIR"));
        let mut g = Game::new(Wad::new(std::fs::read(path).unwrap()).unwrap()).unwrap();
        g.play_music().unwrap();
        g
    }

    /// The player at (64, 64) looking north, in a level without sounds or
    /// music in its data. Its sector is heard from (`x`, 64).
    fn level(map: i32, x: i32) -> Game {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.sound = Sound::default();
        g.map = map;
        g.level.sectors[0].soundorg = (x * FRACUNIT, 64 * FRACUNIT);
        g
    }

    fn heard(map: i32, x: i32) -> Option<(i32, i32)> {
        level(map, x).heard_from(SoundOrigin::Sector(0), START_VOLUME)
    }

    #[test]
    fn far_sounds_are_softer_and_come_from_their_side() {
        // North: the right side is 128 + 96, the left one 128 - 95.
        assert_eq!(heard(1, 64 + 100), Some((64, 224)));
        assert_eq!(heard(1, 64 - 100), Some((64, 33)));
        assert_eq!(heard(1, 64 + 700), Some((32, 224)));
        assert_eq!(heard(1, 64 + 1184), Some((1, 224)));
        // The volume is 0 before the clipping distance.
        assert_eq!(heard(1, 64 + 1185), None);
        assert_eq!(heard(1, 64 + 1201), None);
        // On the eighth level there is always something left.
        assert_eq!(heard(8, 64 + 700), Some((15 + 24, 224)));
        assert_eq!(heard(8, 64 + 9000), Some((15, 224)));
    }

    #[test]
    fn a_level_without_a_music_number_is_fatal() {
        let music = |mode, episode, map| {
            let mut g = level(map, 0);
            (g.mode, g.episode) = (mode, episode);
            g.level_music()
        };
        use GameMode::{Commercial, Retail};
        assert_eq!(music(Retail, 1, 1), MUS_E1M1);
        assert_eq!(music(Retail, 3, 9), MUS_E3M9);
        assert_eq!(music(Retail, 4, 1), MUS_E3M4);
        assert_eq!(music(Retail, 75, 9), MUS_E1M9);
        assert_eq!(music(Commercial, 1, 1), MUS_RUNNIN);
        assert_eq!(music(Commercial, 1, 35), NUMMUSIC - 1);
        assert_eq!(music(Commercial, 1, 36), NUMMUSIC);
        assert_eq!(music(Commercial, 1, i32::MAX), MUS_NONE);
        // `-warp -fast` and the like: the character '-' is episode -3.
        assert_eq!(music(Retail, -3, 1), MUS_NONE);
        assert_eq!(music(Retail, -1, 9), MUS_NONE);

        let mut g = level(1, 0);
        (g.mode, g.episode) = (Retail, -3);
        g.start_level_sound();
        assert_eq!(g.sound.check(), Err(Stop::Fatal("Bad music number 0".into())));
    }

    #[test]
    fn a_switch_turns_back_in_the_middle_of_the_map() {
        let mut g = level(1, 5000);
        g.buttons[1] = Some(Button {
            line: 0,
            part: ButtonPart::Top,
            texture: 0,
            timer: 7,
        });
        assert_eq!(g.place_of(SoundOrigin::Button(0)), Some((7, 0)));
        assert_eq!(g.place_of(SoundOrigin::Button(15)), Some((0, 0)));
        assert_eq!(g.heard_from(SoundOrigin::Button(0), START_VOLUME).unwrap().0, 64);
    }

    /// Takes all channels with effects of this priority.
    fn busy(priority_of: i32) -> (Sound, impl Fn(usize) -> i32) {
        let mut sound = Sound::default();
        for (i, channel) in sound.channels.iter_mut().enumerate() {
            *channel = Some(Channel {
                sfx: i,
                origin: SoundOrigin::Sector(i),
                handle: -1,
            });
        }
        // The effect on channel 5 matters less than the others.
        (sound, move |sfx| if sfx == 5 { priority_of } else { 10 })
    }

    #[test]
    fn a_more_important_effect_takes_the_channel_of_another() {
        let (mut sound, priority_of) = busy(100);
        // A small number is important.
        assert_eq!(sound.free_channel(50, &priority_of), Some(5));
        assert_eq!(sound.channels.iter().flatten().count(), CHANNELS - 1);
        // Now it is free for anything.
        assert_eq!(sound.free_channel(200, &priority_of), Some(5));

        let (mut sound, priority_of) = busy(100);
        assert_eq!(sound.free_channel(10, &priority_of), Some(0));
        let (mut sound, priority_of) = busy(100);
        assert_eq!(sound.free_channel(101, &priority_of), None);
        sound.stop(SoundOrigin::Sector(3));
        assert_eq!(sound.free_channel(101, &priority_of), Some(3));
    }

    #[test]
    fn an_effect_that_the_data_lacks_ends_the_game_only_if_it_is_heard() {
        let mut g = level(1, 64 + 1300);
        g.start_sound(SoundOrigin::Sector(0), SFX_OOF);
        assert_eq!(g.sound.check(), Ok(()));
        let far = g.spawn_mobj(5000 * FRACUNIT, 0, 0, MT_TROOP);
        g.start_sound(SoundOrigin::Thing(far), SFX_OOF);
        assert_eq!(g.sound.check(), Ok(()));
        g.start_sound(SoundOrigin::Nowhere, SFX_OOF);
        assert!(matches!(g.sound.check(), Err(Stop::Fatal(_))));
        // It is told once.
        assert_eq!(g.sound.check(), Ok(()));
    }

    #[test]
    fn only_what_is_heard_takes_a_random_number() {
        let taken = |volume, map, x, origin, sfx| {
            let mut g = level(map, x);
            g.sfx_volume = volume;
            g.random.clear();
            g.start_sound(origin, sfx);
            let next = g.random.m_random();
            g.random.clear();
            (0..9).position(|_| g.random.m_random() == next)
        };
        let sector = SoundOrigin::Sector(0);
        assert_eq!(taken(64, 1, 64, sector, SFX_OOF), Some(1));
        assert_eq!(taken(64, 1, 64 + 1184, sector, SFX_OOF), Some(1));
        // Volume 0 comes before the clipping distance.
        assert_eq!(taken(64, 1, 64 + 1185, sector, SFX_OOF), Some(0));
        assert_eq!(taken(64, 1, 64 + 9000, sector, SFX_OOF), Some(0));
        assert_eq!(taken(64, 8, 64 + 9000, sector, SFX_OOF), Some(1));
        assert_eq!(taken(64, 1, 64, SoundOrigin::Nowhere, SFX_OOF), Some(1));
        assert_eq!(taken(64, 1, 64, SoundOrigin::Nowhere, SFX_ITEMUP), Some(0));
        assert_eq!(taken(64, 1, 64 + 9000, SoundOrigin::Button(15), SFX_OOF), Some(1));
        // Without volume, only what does not come from a place, and what is far
        // away on the eighth level.
        assert_eq!(taken(0, 1, 64, sector, SFX_OOF), Some(0));
        assert_eq!(taken(0, 8, 64, sector, SFX_OOF), Some(0));
        assert_eq!(taken(0, 8, 64 + 9000, sector, SFX_OOF), Some(1));
        assert_eq!(taken(0, 1, 64, SoundOrigin::Nowhere, SFX_OOF), Some(1));
        // The chaingun borrows the sound of the pistol, and gives up earlier.
        assert_eq!(taken(0, 1, 64, SoundOrigin::Nowhere, SFX_CHGUN), Some(0));
        assert_eq!(taken(8, 1, 64, SoundOrigin::Nowhere, SFX_CHGUN), Some(1));
    }
}
