//! Port of `midifile.c`: reads MIDI files of type 0 and 1. Only what the music
//! player acts on is kept; other events remain as `Other`, because they take
//! part in the timing.

/// What an event does. Values are as in the file; the original does not check
/// that they have 7 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    NoteOff { channel: u8, key: u8 },
    NoteOn { channel: u8, key: u8, volume: u8 },
    Controller { channel: u8, controller: u8, value: u8 },
    ProgramChange { channel: u8, program: u8 },
    /// Only the high seven bits of the bend: DOOM ignores the others.
    PitchBend { channel: u8, bend: u8 },
    /// Microseconds per beat.
    Tempo(u32),
    EndOfTrack,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Ticks since the event before it.
    pub delta_time: u32,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidiFile {
    /// Ticks per beat (`MIDI_GetFileTimeDivision`).
    pub time_division: u32,
    /// The events of each track, the last one being its `EndOfTrack`.
    pub tracks: Vec<Vec<Event>>,
}

impl MidiFile {
    /// `MIDI_LoadFile`; `None` where the original refuses the file.
    pub fn parse(data: &[u8]) -> Option<MidiFile> {
        let mut r = Reader { data };
        if r.take(4)? != b"MThd" || r.take(4)? != [0, 0, 0, 6] {
            return None;
        }
        let format = r.be16()?;
        let num_tracks = r.be16()?;
        let division = r.be16()? as i16;
        if format > 1 || num_tracks < 1 {
            return None;
        }
        let time_division = if division < 0 {
            // SMPTE time: frames per second and ticks per frame.
            (-(i32::from(division) / 256) * (i32::from(division) & 0xff)) as u32
        } else {
            division as u32
        };
        let tracks = (0..num_tracks).map(|_| r.track()).collect::<Option<_>>()?;
        Some(MidiFile { time_division, tracks })
    }
}

struct Reader<'a> {
    data: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let bytes = self.data.get(..n)?;
        self.data = &self.data[n..];
        Some(bytes)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    fn be16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_be_bytes([b[0], b[1]]))
    }

    /// `ReadVariableLength`: at most four bytes.
    fn variable_length(&mut self) -> Option<u32> {
        let mut value = 0;
        for _ in 0..4 {
            let b = self.byte()?;
            value = value << 7 | u32::from(b & 0x7f);
            if b & 0x80 == 0 {
                return Some(value);
            }
        }
        None
    }

    /// The length of a track in its header is not used.
    fn track(&mut self) -> Option<Vec<Event>> {
        if self.take(4)? != b"MTrk" {
            return None;
        }
        self.take(4)?;
        let mut events = Vec::new();
        let mut last_status = 0;
        loop {
            let event = self.event(&mut last_status)?;
            events.push(event);
            if event.kind == Kind::EndOfTrack {
                return Some(events);
            }
        }
    }

    fn event(&mut self, last_status: &mut u8) -> Option<Event> {
        let delta_time = self.variable_length()?;
        // Without the top bit it is the first parameter of an event of the
        // same type as the one before.
        if self.data.first()? & 0x80 != 0 {
            *last_status = self.byte()?;
        }
        let status = *last_status;
        let channel = status & 0x0f;
        let kind = match status & 0xf0 {
            0x80 => {
                let key = self.byte()?;
                self.byte()?;
                Kind::NoteOff { channel, key }
            }
            0x90 => Kind::NoteOn { channel, key: self.byte()?, volume: self.byte()? },
            0xa0 => {
                self.take(2)?;
                Kind::Other
            }
            0xb0 => Kind::Controller { channel, controller: self.byte()?, value: self.byte()? },
            0xc0 => Kind::ProgramChange { channel, program: self.byte()? },
            0xd0 => {
                self.byte()?;
                Kind::Other
            }
            0xe0 => {
                self.byte()?;
                Kind::PitchBend { channel, bend: self.byte()? }
            }
            _ => match status {
                0xf0 | 0xf7 => {
                    let length = self.variable_length()?;
                    self.take(length as usize)?;
                    Kind::Other
                }
                0xff => {
                    let meta = self.byte()?;
                    let length = self.variable_length()?;
                    match (meta, self.take(length as usize)?) {
                        (0x2f, _) => Kind::EndOfTrack,
                        (0x51, &[a, b, c]) => Kind::Tempo(u32::from_be_bytes([0, a, b, c])),
                        _ => Kind::Other,
                    }
                }
                _ => return None,
            },
        };
        Some(Event { delta_time, kind })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(division: [u8; 2], track: &[u8]) -> Vec<u8> {
        let mut f = b"MThd\0\0\0\x06\0\0\0\x01".to_vec();
        f.extend(division);
        f.extend(b"MTrk\0\0\0\0");
        f.extend(track);
        f
    }

    #[test]
    fn events_and_running_status() {
        let track = [
            0x81, 0x00, 0x93, 60, 100, // delay 128
            5, 61, 0, // the same event type again
            0, 0xff, 0x51, 3, 1, 2, 3, //
            0, 0xff, 0x51, 2, 1, 2, // a tempo of the wrong size
            0, 0xf0, 1, 9, //
            0, 0xe1, 7, 65, //
            0, 0xff, 0x2f, 0,
        ];
        let f = MidiFile::parse(&file([0, 70], &track)).unwrap();
        assert_eq!(f.time_division, 70);
        let events: Vec<_> = f.tracks[0].iter().map(|e| (e.delta_time, e.kind)).collect();
        assert_eq!(
            events,
            [
                (128, Kind::NoteOn { channel: 3, key: 60, volume: 100 }),
                (5, Kind::NoteOn { channel: 3, key: 61, volume: 0 }),
                (0, Kind::Tempo(0x010203)),
                (0, Kind::Other),
                (0, Kind::Other),
                (0, Kind::PitchBend { channel: 1, bend: 65 }),
                (0, Kind::EndOfTrack),
            ]
        );
    }

    #[test]
    fn smpte_time() {
        // -25 frames a second (0xe7), 40 ticks a frame; C's division rounds
        // toward zero, which makes it 24.
        let f = MidiFile::parse(&file([0xe7, 40], &[0, 0xff, 0x2f, 0])).unwrap();
        assert_eq!(f.time_division, 24 * 40);
    }

    #[test]
    fn refuses_what_the_original_refuses() {
        let end = [0, 0xff, 0x2f, 0];
        let good = file([0, 70], &end);
        assert!(MidiFile::parse(&good).is_some());
        assert!(MidiFile::parse(&good[..good.len() - 1]).is_none());
        for (offset, value) in [(0, b'X'), (7, 7), (9, 2), (11, 0), (11, 2), (14, b'X')] {
            let mut bad = good.clone();
            bad[offset] = value;
            assert!(MidiFile::parse(&bad).is_none(), "{offset}");
        }
        assert!(MidiFile::parse(&file([0, 70], &[0, 60, 1])).is_none()); // no event type yet
        assert!(MidiFile::parse(&file([0, 70], &[0, 0xf1, 0])).is_none());
        assert!(MidiFile::parse(&file([0, 70], &[0x80, 0x80, 0x80, 0x80, 0, 0xff, 0x2f, 0])).is_none());
    }
}
