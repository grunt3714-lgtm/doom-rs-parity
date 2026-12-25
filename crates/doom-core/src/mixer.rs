//! Sound effects (`i_sdlsound.c`): converted to 44100 Hz by Chocolate Doom's
//! own converter, and mixed as `ref/headless/fake_sdl.c` defines. Music is not
//! added here.
//!
//! Pitches are not taken: pitch shifting is off in DOOM (`S_Init`), so every
//! pitch plays the same samples.

use crate::{defs::Defs, wad::Wad};
use std::rc::Rc;

pub const SAMPLE_RATE: u32 = 44100;
/// Stereo samples in one game tic.
pub const SAMPLES_PER_TIC: usize = 1260;
pub const NUM_CHANNELS: usize = 16;

/// Both sides of a converted effect are the same, so only one is kept.
type Samples = Rc<[i16]>;

#[derive(Debug, Clone)]
enum Cached {
    NotLoaded,
    /// The lump is not a sound that can be played.
    Invalid,
    Sound(Samples),
}

/// An effect that is playing.
#[derive(Debug, Clone)]
struct Voice {
    samples: Samples,
    /// How many samples have been played; always less than there are.
    pos: usize,
    left: u8,
    right: u8,
}

/// The effect channels. As in the original, channel numbers can be anything:
/// nothing plays on a channel that does not exist.
#[derive(Debug, Clone)]
pub struct Mixer {
    /// By effect number.
    cache: Vec<Cached>,
    channels: [Option<Voice>; NUM_CHANNELS],
}

impl Default for Mixer {
    fn default() -> Mixer {
        Mixer {
            cache: Vec::new(),
            channels: [const { None }; NUM_CHANNELS],
        }
    }
}

impl Mixer {
    /// `I_StartSound`: plays effect `sfx` in place of what is on the channel.
    /// Returns the channel, or -1 if nothing plays. The error, a missing lump,
    /// is fatal in the original.
    pub fn start(
        &mut self,
        wad: &Wad,
        defs: &Defs,
        sfx: usize,
        channel: i32,
        vol: i32,
        sep: i32,
    ) -> Result<i32, String> {
        let sound = self.load(wad, defs, sfx)?;
        let Some(voice) = self.channel(channel) else {
            return Ok(-1);
        };
        *voice = None;
        let Some(samples) = sound else {
            return Ok(-1);
        };
        if !samples.is_empty() {
            let (left, right) = panning(vol, sep);
            *voice = Some(Voice {
                samples,
                pos: 0,
                left,
                right,
            });
        }
        Ok(channel)
    }

    /// `I_UpdateSoundParams`: volume 0 to 127, and separation from 0 (left) to
    /// 254 (right).
    pub fn update_params(&mut self, channel: i32, vol: i32, sep: i32) {
        if let Some(Some(voice)) = self.channel(channel) {
            (voice.left, voice.right) = panning(vol, sep);
        }
    }

    /// `I_StopSound`
    pub fn stop(&mut self, channel: i32) {
        if let Some(voice) = self.channel(channel) {
            *voice = None;
        }
    }

    /// `I_SoundIsPlaying`
    pub fn is_playing(&self, channel: i32) -> bool {
        usize::try_from(channel)
            .ok()
            .and_then(|c| self.channels.get(c))
            .is_some_and(Option::is_some)
    }

    /// Writes the next samples of all channels to `out`: left, right, left...
    pub fn mix(&mut self, out: &mut [i16]) {
        out.fill(0);
        for channel in &mut self.channels {
            let Some(voice) = channel else { continue };
            let left = f32::from(voice.left) / 255.0;
            let right = f32::from(voice.right) / 255.0;
            let samples = &voice.samples[voice.pos..];
            for (o, &s) in out.chunks_exact_mut(2).zip(samples) {
                let s = f32::from(s);
                o[0] = o[0].saturating_add((s * left) as i16);
                o[1] = o[1].saturating_add((s * right) as i16);
            }
            voice.pos += samples.len().min(out.len() / 2);
            if voice.pos == voice.samples.len() {
                *channel = None;
            }
        }
    }

    fn channel(&mut self, channel: i32) -> Option<&mut Option<Voice>> {
        self.channels.get_mut(usize::try_from(channel).ok()?)
    }

    /// The converted effect, or `None` if its lump is not a playable sound.
    fn load(&mut self, wad: &Wad, defs: &Defs, sfx: usize) -> Result<Option<Samples>, String> {
        if self.cache.len() < defs.sfx.len() {
            self.cache.resize(defs.sfx.len(), Cached::NotLoaded);
        }
        let info = defs.sfx.get(sfx).ok_or("no such sound effect")?;
        if let Cached::NotLoaded = self.cache[sfx] {
            let name = info.link.map_or(info.name, |l| defs.sfx[l].name);
            let lump = wad.lump_by_name(&format!("ds{}", defs.strings.get(name)))?;
            self.cache[sfx] = match parse(lump.bytes()) {
                Some((rate, data)) => Cached::Sound(expand(data, rate)?.into()),
                None => Cached::Invalid,
            };
        }
        Ok(match &self.cache[sfx] {
            Cached::Sound(samples) => Some(samples.clone()),
            _ => None,
        })
    }
}

/// The volume of each side (`I_SDL_UpdateSoundParams`).
fn panning(vol: i32, sep: i32) -> (u8, u8) {
    let (vol, sep) = (vol.clamp(0, 127), sep.clamp(0, 254));
    // At most 254.
    let side = |s: i32| (s * vol / 127) as u8;
    (side(254 - sep), side(sep))
}

/// The sample rate and the unsigned 8-bit samples of a sound lump, if it is
/// valid (`CacheSFX`). DMX skips the first and the last 16 samples.
fn parse(lump: &[u8]) -> Option<(u32, &[u8])> {
    let (header, data) = lump.split_first_chunk::<8>()?;
    let &[3, 0, r0, r1, l0, l1, l2, l3] = header else {
        return None;
    };
    let length = u32::from_le_bytes([l0, l1, l2, l3]) as usize;
    if length <= 48 {
        return None;
    }
    let data = data.get(..length)?;
    Some((u16::from_le_bytes([r0, r1]).into(), &data[16..length - 16]))
}

/// The `else` branch of `ExpandSoundData_SDL`: takes the nearest earlier sample,
/// then smooths with a low-pass filter. The error is a division by zero in the
/// original.
fn expand(data: &[u8], rate: u32) -> Result<Vec<i16>, String> {
    let length = (data.len() as u64 * u64::from(SAMPLE_RATE))
        .checked_div(rate.into())
        .ok_or("a sound with sample rate 0")? as usize;
    // 24.8 fixed point, rounded down, so it drifts a little.
    let step = (data.len() << 8)
        .checked_div(length)
        .ok_or("a sound too short to convert")?;
    let mut out: Vec<i16> = (0..length)
        .map(|i| (i32::from(data[(i * step) >> 8]) * 0x101 - 0x8000) as i16)
        .collect();

    // The order of the operations and the rounding to `f32` are the original's.
    let dt = 1.0 / SAMPLE_RATE as f32;
    let rc = 1.0 / (3.14_f32 * rate as f32);
    let alpha = dt / (rc + dt);
    for i in 1..out.len() {
        out[i] = (alpha * f32::from(out[i]) + (1.0 - alpha) * f32::from(out[i - 1])) as i16;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lump(rate: u16, length: u32, data: &[u8]) -> Vec<u8> {
        let mut l = vec![3, 0];
        l.extend(rate.to_le_bytes());
        l.extend(length.to_le_bytes());
        l.extend(data);
        l
    }

    fn playing(samples: &[i16], left: u8, right: u8) -> Option<Voice> {
        Some(Voice {
            samples: samples.into(),
            pos: 0,
            left,
            right,
        })
    }

    #[test]
    fn checks_the_lump_and_skips_its_padding() {
        let data: Vec<u8> = (0..60).collect();
        assert_eq!(parse(&lump(11025, 50, &data)), Some((11025, &data[16..34])));
        assert_eq!(parse(&lump(11025, 60, &data)), Some((11025, &data[16..44])));
        assert_eq!(parse(&lump(11025, 48, &data)), None);
        assert_eq!(parse(&lump(11025, 61, &data)), None);
        assert_eq!(parse(&lump(11025, u32::MAX, &data)), None);
        assert_eq!(parse(&[3, 0, 1]), None);
        let mut other = lump(11025, 50, &data);
        other[0] = 1;
        assert_eq!(parse(&other), None);
    }

    #[test]
    fn repeats_samples_and_smooths_them() {
        // The first sample is not filtered; at 44100 Hz alpha is 3.14 / 4.14.
        assert_eq!(expand(&[0, 255], 44100).unwrap(), [-32768, 16937]);
        assert_eq!(expand(&[128; 3], 11025).unwrap(), [128; 12]);
        assert_eq!(expand(&[128; 4], 66150).unwrap().len(), 2);
        assert!(expand(&[128; 17], 0).is_err());
    }

    #[test]
    fn volume_and_separation_are_clamped() {
        assert_eq!(panning(127, 127), (127, 127));
        assert_eq!(panning(127, 300), (0, 254));
        assert_eq!(panning(999, -1), (254, 0));
        assert_eq!(panning(-5, 127), (0, 0));
        assert_eq!(panning(64, 100), (77, 50));
    }

    #[test]
    fn channels_are_clamped_one_after_another() {
        let mut m = Mixer::default();
        m.channels[0] = playing(&[30000, -3, 5], 255, 128);
        m.channels[1] = playing(&[30000], 255, 0);
        m.channels[9] = playing(&[-10000; 2], 255, 255);
        let mut out = [7; 4];
        m.mix(&mut out);
        assert_eq!(out, [22767, 5058, -10003, -10001]);
        assert_eq!([0, 1, 9].map(|c| m.is_playing(c)), [true, false, false]);
        m.mix(&mut out);
        assert_eq!(out, [5, 2, 0, 0]);
        assert!(!m.is_playing(0));
    }

    #[test]
    fn channels_that_do_not_exist_are_ignored() {
        let mut m = Mixer::default();
        for c in [-1, 16, i32::MAX] {
            m.stop(c);
            m.update_params(c, 1, 1);
            assert!(!m.is_playing(c));
        }
    }
}
