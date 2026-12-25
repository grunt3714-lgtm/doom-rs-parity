//! Port of `mus2mid.c`: a MUS song becomes a single-track, type 0 MIDI file.

const NUM_CHANNELS: usize = 16;
const MIDI_PERCUSSION_CHAN: u8 = 9;
const MUS_PERCUSSION_CHAN: usize = 15;

// MUS event codes
const MUS_RELEASE_KEY: u8 = 0x00;
const MUS_PRESS_KEY: u8 = 0x10;
const MUS_PITCH_WHEEL: u8 = 0x20;
const MUS_SYSTEM_EVENT: u8 = 0x30;
const MUS_CHANGE_CONTROLLER: u8 = 0x40;
const MUS_SCORE_END: u8 = 0x60;

// MIDI event codes
const MIDI_RELEASE_KEY: u8 = 0x80;
const MIDI_PRESS_KEY: u8 = 0x90;
const MIDI_CHANGE_CONTROLLER: u8 = 0xb0;
const MIDI_CHANGE_PATCH: u8 = 0xc0;
const MIDI_PITCH_WHEEL: u8 = 0xe0;

const ALL_NOTES_OFF: u8 = 0x7b;

const MUS_HEADER_SIZE: usize = 14;
/// Where the header keeps the offset of the first event.
const SCORE_START: usize = 6;

/// MIDI header and track header; the last four bytes are the track length.
const MIDI_HEADER: [u8; 22] = *b"MThd\0\0\0\x06\0\0\0\x01\0\x46MTrk\0\0\0\0";
const TRACK_SIZE: usize = 18;

const CONTROLLER_MAP: [u8; 15] = [
    0x00, 0x20, 0x01, 0x07, 0x0a, 0x0b, 0x5b, 0x5d, 0x40, 0x43, 0x78, 0x7b, 0x7e, 0x7f, 0x79,
];

/// The converter. The original keeps the last velocity of each MIDI channel and
/// the time not yet written in static variables, so both carry over from one
/// song to the next, also from a song that failed: use one converter for all
/// the songs of a game.
#[derive(Debug, Clone)]
pub struct Converter {
    velocities: [u8; NUM_CHANNELS],
    queued_time: u32,
}

impl Default for Converter {
    fn default() -> Self {
        Converter { velocities: [127; NUM_CHANNELS], queued_time: 0 }
    }
}

impl Converter {
    /// The MIDI file for a MUS song, or `None` where the original fails. Like
    /// the original, this does not look at the "MUS" signature.
    pub fn convert(&mut self, mus: &[u8]) -> Option<Vec<u8>> {
        let header = mus.get(..MUS_HEADER_SIZE)?;
        let start = u16::from_le_bytes([header[SCORE_START], header[SCORE_START + 1]]);
        let mut input = mus.get(usize::from(start)..)?.iter().copied();
        let mut track = Track {
            state: self,
            channel_map: [None; NUM_CHANNELS],
            out: MIDI_HEADER.to_vec(),
        };

        loop {
            // A block of events, up to one with the top bit set.
            loop {
                let descriptor = input.next()?;
                let channel = track.midi_channel(usize::from(descriptor & 0x0f));
                match descriptor & 0x70 {
                    MUS_RELEASE_KEY => {
                        let key = input.next()?;
                        track.event(&[MIDI_RELEASE_KEY | channel, key & 0x7f, 0]);
                    }
                    MUS_PRESS_KEY => {
                        let key = input.next()?;
                        let velocity = usize::from(channel);
                        if key & 0x80 != 0 {
                            track.state.velocities[velocity] = input.next()? & 0x7f;
                        }
                        let velocity = track.state.velocities[velocity];
                        track.event(&[MIDI_PRESS_KEY | channel, key & 0x7f, velocity]);
                    }
                    MUS_PITCH_WHEEL => {
                        // The original does not fail here at the end of the
                        // data, but it does at the read that must follow.
                        let wheel = u16::from(input.next()?) * 64;
                        track.event(&[
                            MIDI_PITCH_WHEEL | channel,
                            (wheel & 0x7f) as u8,
                            (wheel >> 7) as u8,
                        ]);
                    }
                    MUS_SYSTEM_EVENT => {
                        let controller = input.next()?;
                        if !(10..=14).contains(&controller) {
                            return None;
                        }
                        track.controller(channel, CONTROLLER_MAP[usize::from(controller)], 0);
                    }
                    MUS_CHANGE_CONTROLLER => {
                        let controller = input.next()?;
                        let value = input.next()?;
                        match controller {
                            0 => track.event(&[MIDI_CHANGE_PATCH | channel, value & 0x7f]),
                            1..=9 => {
                                let controller = CONTROLLER_MAP[usize::from(controller)];
                                track.controller(channel, controller, value);
                            }
                            _ => return None,
                        }
                    }
                    MUS_SCORE_END => return Some(track.finish()),
                    _ => return None,
                }
                if descriptor & 0x80 != 0 {
                    break;
                }
            }

            let mut delay = 0u32;
            loop {
                let byte = input.next()?;
                delay = delay.wrapping_mul(128).wrapping_add(u32::from(byte & 0x7f));
                if byte & 0x80 == 0 {
                    break;
                }
            }
            track.state.queued_time = track.state.queued_time.wrapping_add(delay);
        }
    }
}

/// The MIDI track being written.
struct Track<'a> {
    state: &'a mut Converter,
    channel_map: [Option<u8>; NUM_CHANNELS],
    out: Vec<u8>,
}

impl Track<'_> {
    /// Write the queued time as a variable-length number. It is collected in 32
    /// bits, so of a time of 2^28 or more only the high digits survive.
    fn time(&mut self) {
        let mut time = std::mem::take(&mut self.state.queued_time);
        let mut buffer = time & 0x7f;
        loop {
            time >>= 7;
            if time == 0 {
                break;
            }
            buffer = (buffer << 8) | (time & 0x7f) | 0x80;
        }
        loop {
            self.out.push(buffer as u8);
            if buffer & 0x80 == 0 {
                break;
            }
            buffer >>= 8;
        }
    }

    fn event(&mut self, bytes: &[u8]) {
        self.time();
        self.out.extend_from_slice(bytes);
    }

    /// MUS values can have 8 bits; MIDI players accept only 7.
    fn controller(&mut self, channel: u8, controller: u8, value: u8) {
        self.event(&[MIDI_CHANGE_CONTROLLER | channel, controller, value.min(0x7f)]);
    }

    /// The MIDI channel for a MUS channel. Channels are given out in order of
    /// first use, leaving out percussion, and start with "all notes off".
    fn midi_channel(&mut self, mus_channel: usize) -> u8 {
        if mus_channel == MUS_PERCUSSION_CHAN {
            return MIDI_PERCUSSION_CHAN;
        }
        if let Some(channel) = self.channel_map[mus_channel] {
            return channel;
        }
        let mut channel = self.channel_map.iter().flatten().max().map_or(0, |max| max + 1);
        if channel == MIDI_PERCUSSION_CHAN {
            channel += 1;
        }
        self.channel_map[mus_channel] = Some(channel);
        self.controller(channel, ALL_NOTES_OFF, 0);
        channel
    }

    fn finish(mut self) -> Vec<u8> {
        self.event(&[0xff, 0x2f, 0x00]);
        let size = (self.out.len() - MIDI_HEADER.len()) as u32;
        self.out[TRACK_SIZE..MIDI_HEADER.len()].copy_from_slice(&size.to_be_bytes());
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(events: &[u8]) -> Vec<u8> {
        let mut mus = b"MUS\x1a\0\0\x0e\0\0\0\0\0\0\0".to_vec();
        mus.extend_from_slice(events);
        mus
    }

    fn track(converter: &mut Converter, events: &[u8]) -> Option<Vec<u8>> {
        converter.convert(&song(events)).map(|midi| midi[MIDI_HEADER.len()..].to_vec())
    }

    #[test]
    fn header_and_track_length() {
        let midi = Converter::default().convert(&song(&[0x6f])).unwrap();
        assert_eq!(midi, *b"MThd\0\0\0\x06\0\0\0\x01\0\x46MTrk\0\0\0\x04\0\xff\x2f\0");
    }

    #[test]
    fn velocity_and_time_outlive_a_failed_song() {
        let mut c = Converter::default();
        // Velocity 5, then a delay of 3, then an unknown event.
        assert_eq!(track(&mut c, &[0x9f, 0x80 | 60, 5, 3, 0x5f]), None);
        assert_eq!(
            track(&mut c, &[0x1f, 61, 0x6f]).unwrap(),
            [3, 0x99, 61, 5, 0, 0xff, 0x2f, 0]
        );
    }

    #[test]
    fn channels_skip_percussion() {
        let mut events: Vec<u8> = (0..15).rev().flat_map(|c| [c, 1]).collect();
        events.push(0x6f);
        let midi = track(&mut Converter::default(), &events).unwrap();
        let used: Vec<u8> = midi.chunks(8).take(15).map(|e| e[1] & 0x0f).collect();
        assert_eq!(used, [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15]);
    }

    #[test]
    fn failures() {
        let fails = |events: &[u8]| track(&mut Converter::default(), events).is_none();
        assert!(Converter::default().convert(b"MUS\x1a").is_none());
        assert!(fails(&[])); // the score starts at the end of the data
        assert!(fails(&[0x0f, 1])); // no score end
        assert!(fails(&[0x2f])); // no pitch
        assert!(fails(&[0x3f, 9, 0x6f]));
        assert!(fails(&[0x3f, 15, 0x6f]));
        assert!(fails(&[0x4f, 10, 0, 0x6f]));
        assert!(fails(&[0x7f, 0x6f]));
        assert!(fails(&[0x8f, 1, 0x80])); // no end of the delay
    }
}
