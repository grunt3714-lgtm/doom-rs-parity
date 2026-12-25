//! Port of `i_oplmusic.c`: plays MUS and MIDI songs on the emulated FM chip,
//! with the instruments of the GENMIDI lump.
//!
//! Only what DOOM 1.9 does with the default settings is here: an OPL2 with nine
//! voices. The OPL3 mode (`DMXOPTION`) and the voice allocation of version
//! 1.666 are left out.

use crate::{
    midifile::{Kind, MidiFile},
    mus2mid::Converter,
    opl_driver::Driver,
};

const NUM_VOICES: usize = 9;
const NUM_OPERATORS: u32 = 21;
const NUM_CHANNELS: usize = 16;
const MAX_MIDI_LENGTH: usize = 96 * 1024;

// Chip registers
const WAVEFORM_ENABLE: u32 = 0x01;
const FM_MODE: u32 = 0x08;
const TREMOLO: u32 = 0x20;
const LEVEL: u32 = 0x40;
const ATTACK: u32 = 0x60;
const SUSTAIN: u32 = 0x80;
const WAVEFORM: u32 = 0xe0;
const FREQ_1: u32 = 0xa0;
const FREQ_2: u32 = 0xb0;
const FEEDBACK: u32 = 0xc0;

const CONTROLLER_VOLUME: u8 = 0x07;
const CONTROLLER_ALL_NOTES_OFF: u8 = 0x7b;

/// The registers of the chip's left and right outputs, both on. An OPL2 has no
/// panning and ignores them, but the emulator is an OPL3.
const PAN_BOTH: u32 = 0x30;

/// The two operators of each voice.
const OPERATORS: [[u32; NUM_VOICES]; 2] = [
    [0x00, 0x01, 0x02, 0x08, 0x09, 0x0a, 0x10, 0x11, 0x12],
    [0x03, 0x04, 0x05, 0x0b, 0x0c, 0x0d, 0x13, 0x14, 0x15],
];

/// Frequency values for the notes, 32 steps to a semitone. The last value is
/// what the original reads past the end of DMX's table.
#[rustfmt::skip]
const FREQUENCY_CURVE: [u16; 668] = [
    0x133, 0x133, 0x134, 0x134, 0x135, 0x136, 0x136, 0x137, 0x137, 0x138, 0x138, 0x139,
    0x139, 0x13a, 0x13b, 0x13b, 0x13c, 0x13c, 0x13d, 0x13d, 0x13e, 0x13f, 0x13f, 0x140,
    0x140, 0x141, 0x142, 0x142, 0x143, 0x143, 0x144, 0x144, 0x145, 0x146, 0x146, 0x147,
    0x147, 0x148, 0x149, 0x149, 0x14a, 0x14a, 0x14b, 0x14c, 0x14c, 0x14d, 0x14d, 0x14e,
    0x14f, 0x14f, 0x150, 0x150, 0x151, 0x152, 0x152, 0x153, 0x153, 0x154, 0x155, 0x155,
    0x156, 0x157, 0x157, 0x158, 0x158, 0x159, 0x15a, 0x15a, 0x15b, 0x15b, 0x15c, 0x15d,
    0x15d, 0x15e, 0x15f, 0x15f, 0x160, 0x161, 0x161, 0x162, 0x162, 0x163, 0x164, 0x164,
    0x165, 0x166, 0x166, 0x167, 0x168, 0x168, 0x169, 0x16a, 0x16a, 0x16b, 0x16c, 0x16c,
    0x16d, 0x16e, 0x16e, 0x16f, 0x170, 0x170, 0x171, 0x172, 0x172, 0x173, 0x174, 0x174,
    0x175, 0x176, 0x176, 0x177, 0x178, 0x178, 0x179, 0x17a, 0x17a, 0x17b, 0x17c, 0x17c,
    0x17d, 0x17e, 0x17e, 0x17f, 0x180, 0x181, 0x181, 0x182, 0x183, 0x183, 0x184, 0x185,
    0x185, 0x186, 0x187, 0x188, 0x188, 0x189, 0x18a, 0x18a, 0x18b, 0x18c, 0x18d, 0x18d,
    0x18e, 0x18f, 0x18f, 0x190, 0x191, 0x192, 0x192, 0x193, 0x194, 0x194, 0x195, 0x196,
    0x197, 0x197, 0x198, 0x199, 0x19a, 0x19a, 0x19b, 0x19c, 0x19d, 0x19d, 0x19e, 0x19f,
    0x1a0, 0x1a0, 0x1a1, 0x1a2, 0x1a3, 0x1a3, 0x1a4, 0x1a5, 0x1a6, 0x1a6, 0x1a7, 0x1a8,
    0x1a9, 0x1a9, 0x1aa, 0x1ab, 0x1ac, 0x1ad, 0x1ad, 0x1ae, 0x1af, 0x1b0, 0x1b0, 0x1b1,
    0x1b2, 0x1b3, 0x1b4, 0x1b4, 0x1b5, 0x1b6, 0x1b7, 0x1b8, 0x1b8, 0x1b9, 0x1ba, 0x1bb,
    0x1bc, 0x1bc, 0x1bd, 0x1be, 0x1bf, 0x1c0, 0x1c0, 0x1c1, 0x1c2, 0x1c3, 0x1c4, 0x1c4,
    0x1c5, 0x1c6, 0x1c7, 0x1c8, 0x1c9, 0x1c9, 0x1ca, 0x1cb, 0x1cc, 0x1cd, 0x1ce, 0x1ce,
    0x1cf, 0x1d0, 0x1d1, 0x1d2, 0x1d3, 0x1d3, 0x1d4, 0x1d5, 0x1d6, 0x1d7, 0x1d8, 0x1d8,
    0x1d9, 0x1da, 0x1db, 0x1dc, 0x1dd, 0x1de, 0x1de, 0x1df, 0x1e0, 0x1e1, 0x1e2, 0x1e3,
    0x1e4, 0x1e5, 0x1e5, 0x1e6, 0x1e7, 0x1e8, 0x1e9, 0x1ea, 0x1eb, 0x1ec, 0x1ed, 0x1ed,
    0x1ee, 0x1ef, 0x1f0, 0x1f1, 0x1f2, 0x1f3, 0x1f4, 0x1f5, 0x1f6, 0x1f6, 0x1f7, 0x1f8,
    0x1f9, 0x1fa, 0x1fb, 0x1fc, 0x1fd, 0x1fe, 0x1ff, 0x200, 0x201, 0x201, 0x202, 0x203,
    0x204, 0x205, 0x206, 0x207, 0x208, 0x209, 0x20a, 0x20b, 0x20c, 0x20d, 0x20e, 0x20f,
    0x210, 0x210, 0x211, 0x212, 0x213, 0x214, 0x215, 0x216, 0x217, 0x218, 0x219, 0x21a,
    0x21b, 0x21c, 0x21d, 0x21e, 0x21f, 0x220, 0x221, 0x222, 0x223, 0x224, 0x225, 0x226,
    0x227, 0x228, 0x229, 0x22a, 0x22b, 0x22c, 0x22d, 0x22e, 0x22f, 0x230, 0x231, 0x232,
    0x233, 0x234, 0x235, 0x236, 0x237, 0x238, 0x239, 0x23a, 0x23b, 0x23c, 0x23d, 0x23e,
    0x23f, 0x240, 0x241, 0x242, 0x244, 0x245, 0x246, 0x247, 0x248, 0x249, 0x24a, 0x24b,
    0x24c, 0x24d, 0x24e, 0x24f, 0x250, 0x251, 0x252, 0x253, 0x254, 0x256, 0x257, 0x258,
    0x259, 0x25a, 0x25b, 0x25c, 0x25d, 0x25e, 0x25f, 0x260, 0x262, 0x263, 0x264, 0x265,
    0x266, 0x267, 0x268, 0x269, 0x26a, 0x26c, 0x26d, 0x26e, 0x26f, 0x270, 0x271, 0x272,
    0x273, 0x275, 0x276, 0x277, 0x278, 0x279, 0x27a, 0x27b, 0x27d, 0x27e, 0x27f, 0x280,
    0x281, 0x282, 0x284, 0x285, 0x286, 0x287, 0x288, 0x289, 0x28b, 0x28c, 0x28d, 0x28e,
    0x28f, 0x290, 0x292, 0x293, 0x294, 0x295, 0x296, 0x298, 0x299, 0x29a, 0x29b, 0x29c,
    0x29e, 0x29f, 0x2a0, 0x2a1, 0x2a2, 0x2a4, 0x2a5, 0x2a6, 0x2a7, 0x2a9, 0x2aa, 0x2ab,
    0x2ac, 0x2ae, 0x2af, 0x2b0, 0x2b1, 0x2b2, 0x2b4, 0x2b5, 0x2b6, 0x2b7, 0x2b9, 0x2ba,
    0x2bb, 0x2bd, 0x2be, 0x2bf, 0x2c0, 0x2c2, 0x2c3, 0x2c4, 0x2c5, 0x2c7, 0x2c8, 0x2c9,
    0x2cb, 0x2cc, 0x2cd, 0x2ce, 0x2d0, 0x2d1, 0x2d2, 0x2d4, 0x2d5, 0x2d6, 0x2d8, 0x2d9,
    0x2da, 0x2dc, 0x2dd, 0x2de, 0x2e0, 0x2e1, 0x2e2, 0x2e4, 0x2e5, 0x2e6, 0x2e8, 0x2e9,
    0x2ea, 0x2ec, 0x2ed, 0x2ee, 0x2f0, 0x2f1, 0x2f2, 0x2f4, 0x2f5, 0x2f6, 0x2f8, 0x2f9,
    0x2fb, 0x2fc, 0x2fd, 0x2ff, 0x300, 0x302, 0x303, 0x304, 0x306, 0x307, 0x309, 0x30a,
    0x30b, 0x30d, 0x30e, 0x310, 0x311, 0x312, 0x314, 0x315, 0x317, 0x318, 0x31a, 0x31b,
    0x31c, 0x31e, 0x31f, 0x321, 0x322, 0x324, 0x325, 0x327, 0x328, 0x329, 0x32b, 0x32c,
    0x32e, 0x32f, 0x331, 0x332, 0x334, 0x335, 0x337, 0x338, 0x33a, 0x33b, 0x33d, 0x33e,
    0x340, 0x341, 0x343, 0x344, 0x346, 0x347, 0x349, 0x34a, 0x34c, 0x34d, 0x34f, 0x350,
    0x352, 0x353, 0x355, 0x357, 0x358, 0x35a, 0x35b, 0x35d, 0x35e, 0x360, 0x361, 0x363,
    0x365, 0x366, 0x368, 0x369, 0x36b, 0x36c, 0x36e, 0x370, 0x371, 0x373, 0x374, 0x376,
    0x378, 0x379, 0x37b, 0x37c, 0x37e, 0x380, 0x381, 0x383, 0x384, 0x386, 0x388, 0x389,
    0x38b, 0x38d, 0x38e, 0x390, 0x392, 0x393, 0x395, 0x397, 0x398, 0x39a, 0x39c, 0x39d,
    0x39f, 0x3a1, 0x3a2, 0x3a4, 0x3a6, 0x3a7, 0x3a9, 0x3ab, 0x3ac, 0x3ae, 0x3b0, 0x3b1,
    0x3b3, 0x3b5, 0x3b7, 0x3b8, 0x3ba, 0x3bc, 0x3bd, 0x3bf, 0x3c1, 0x3c3, 0x3c4, 0x3c6,
    0x3c8, 0x3ca, 0x3cb, 0x3cd, 0x3cf, 0x3d1, 0x3d2, 0x3d4, 0x3d6, 0x3d8, 0x3da, 0x3db,
    0x3dd, 0x3df, 0x3e1, 0x3e3, 0x3e4, 0x3e6, 0x3e8, 0x3ea, 0x3ec, 0x3ed, 0x3ef, 0x3f1,
    0x3f3, 0x3f5, 0x3f6, 0x3f8, 0x3fa, 0x3fc, 0x3fe, 0x36c,
];

/// From MIDI volume to the chip's level.
#[rustfmt::skip]
const VOLUME_MAPPING: [u8; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23,
    25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47, 49,
    50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66, 67, 68, 69, 71, 72,
    73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84, 85, 86, 87, 88,
    89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101,
    101, 102, 103, 103, 104, 105, 105, 106, 107, 107, 108, 109, 109, 110, 110, 111,
    112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118, 119, 119, 120,
    120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];

// The GENMIDI lump: a header, then 128 instruments and 47 percussion sounds.
const GENMIDI_HEADER: usize = 8;
const INSTRUMENT_SIZE: usize = 36;
const FIRST_PERCUSSION: usize = 128;
const FLAG_FIXED: u16 = 0x0001;
const FLAG_TWO_VOICES: u16 = 0x0004;

#[derive(Debug, Clone, Copy)]
struct Operator {
    tremolo: u8,
    attack: u8,
    sustain: u8,
    waveform: u8,
    scale: u8,
    level: u8,
}

/// `genmidi_voice_t`
#[derive(Debug, Clone, Copy)]
struct InstrumentVoice {
    modulator: Operator,
    feedback: u8,
    carrier: Operator,
    base_note_offset: i16,
}

/// `genmidi_instr_t`
#[derive(Debug, Clone, Copy)]
struct Instrument {
    flags: u16,
    fine_tuning: u8,
    fixed_note: u8,
    voices: [InstrumentVoice; 2],
}

impl Instrument {
    fn parse(b: &[u8; INSTRUMENT_SIZE]) -> Instrument {
        let operator = |at: usize| Operator {
            tremolo: b[at],
            attack: b[at + 1],
            sustain: b[at + 2],
            waveform: b[at + 3],
            scale: b[at + 4],
            level: b[at + 5],
        };
        let voice = |at: usize| InstrumentVoice {
            modulator: operator(at),
            feedback: b[at + 6],
            carrier: operator(at + 7),
            base_note_offset: i16::from_le_bytes([b[at + 14], b[at + 15]]),
        };
        Instrument {
            flags: u16::from_le_bytes([b[0], b[1]]),
            fine_tuning: b[2],
            fixed_note: b[3],
            voices: [voice(4), voice(20)],
        }
    }
}

/// The instruments by number. A song can ask for up to number 255, which reads
/// the percussion sounds and then the names that follow them in the lump, as in
/// the original; past the end of the lump there are zeros.
fn load_instruments(genmidi: &[u8]) -> Vec<Instrument> {
    (0..256)
        .map(|i| {
            let start = GENMIDI_HEADER + i * INSTRUMENT_SIZE;
            Instrument::parse(&std::array::from_fn(|n| genmidi.get(start + n).copied().unwrap_or(0)))
        })
        .collect()
}

/// `opl_channel_data_t`; channel 15 is percussion, as in MUS.
#[derive(Debug, Clone, Copy, Default)]
struct Channel {
    instrument: usize,
    volume: u32,
    volume_base: u32,
    bend: i32,
}

/// `opl_voice_t`
#[derive(Debug, Clone, Copy, Default)]
struct Voice {
    /// The instrument that the chip's registers hold, and which of its voices.
    instrument: Option<usize>,
    instrument_voice: usize,
    channel: Option<usize>,
    key: u8,
    note: u8,
    freq: u32,
    note_volume: u8,
    /// Level registers.
    carrier_volume: u32,
    modulator_volume: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Callback {
    DelayOver,
    RestartSong,
    /// The next event of a track.
    Track(usize),
}

/// The music module. Give it the samples of every tic, also when no song plays.
pub struct Music {
    driver: Driver<Callback>,
    converter: Converter,
    instruments: Vec<Instrument>,
    voices: [Voice; NUM_VOICES],
    free: Vec<usize>,
    allocated: Vec<usize>,
    channels: [Channel; NUM_CHANNELS],
    current_volume: u32,
    /// The volume when the song started: a limit to what the song sets.
    start_volume: u32,
    song: Option<Song>,
}

struct Song {
    file: MidiFile,
    /// The next event of each track.
    positions: Vec<usize>,
    running_tracks: usize,
    looping: bool,
    us_per_beat: u32,
}

impl Music {
    /// `I_OPL_InitMusic`, with the contents of the GENMIDI lump.
    pub fn new(genmidi: &[u8]) -> Music {
        let mut music = Music {
            driver: Driver::new(),
            converter: Converter::default(),
            instruments: load_instruments(genmidi),
            voices: [Voice::default(); NUM_VOICES],
            free: (0..NUM_VOICES).collect(),
            allocated: Vec::with_capacity(NUM_VOICES),
            channels: [Channel::default(); NUM_CHANNELS],
            current_volume: 0,
            start_volume: 0,
            song: None,
        };
        // The chip is looked for twice, with a delay of 1 ms each. The samples
        // that pass meanwhile are lost (docs/FORMAT.md).
        for _ in 0..2 {
            music.driver.set_callback(1000, Callback::DelayOver);
            music.mix(&mut [0; 2 * 64]);
        }
        music.init_registers();
        music
    }

    /// `OPL_InitRegisters`. Some of these registers do not exist, and the
    /// ranges are one too long, but this is what DOOM does.
    fn init_registers(&mut self) {
        for r in LEVEL..=LEVEL + NUM_OPERATORS {
            self.driver.write(r, 0x3f);
        }
        for r in ATTACK..=WAVEFORM + NUM_OPERATORS {
            self.driver.write(r, 0);
        }
        for r in 1..LEVEL {
            self.driver.write(r, 0);
        }
        self.driver.write(WAVEFORM_ENABLE, 0x20);
        self.driver.write(FM_MODE, 0x40);
    }

    /// Add music to stereo samples, clamped (`OPL_Mix_Callback`).
    pub fn mix(&mut self, mut buffer: &mut [i16]) {
        while !buffer.is_empty() {
            let samples = self.driver.samples_until_callback(buffer.len() / 2);
            let (now, rest) = buffer.split_at_mut(samples * 2);
            self.driver.generate(now);
            buffer = rest;
            while let Some(callback) = self.driver.due_callback() {
                match callback {
                    Callback::DelayOver => {}
                    Callback::RestartSong => self.restart_song(),
                    Callback::Track(track) => self.track_event(track),
                }
            }
        }
    }

    /// `I_OPL_RegisterSong`: read a MIDI or MUS song; `None` if it is neither.
    pub fn register_song(&mut self, data: &[u8]) -> Option<MidiFile> {
        if data.len() > 4 && data.starts_with(b"MThd") && data.len() < MAX_MIDI_LENGTH {
            MidiFile::parse(data)
        } else {
            MidiFile::parse(&self.converter.convert(data)?)
        }
    }

    /// `I_OPL_PlaySong`. Stop the song before first. This also ends a pause.
    pub fn play_song(&mut self, file: MidiFile, looping: bool) {
        let tracks = file.tracks.len();
        self.start_volume = self.current_volume;
        self.song = Some(Song {
            positions: vec![0; tracks],
            running_tracks: tracks,
            looping,
            us_per_beat: 500_000,
            file,
        });
        for track in 0..tracks {
            self.schedule_track(track);
        }
        self.init_channels();
        self.driver.paused = false;
    }

    /// `I_OPL_StopSong`
    pub fn stop_song(&mut self) {
        self.driver.clear_callbacks();
        for channel in 0..NUM_CHANNELS {
            self.all_notes_off(channel);
        }
        self.song = None;
    }

    /// `I_OPL_PauseSong`: percussion sounds on.
    pub fn pause(&mut self) {
        self.driver.paused = true;
        for v in 0..NUM_VOICES {
            let voice = &self.voices[v];
            if voice.channel.is_some() && voice.instrument < Some(FIRST_PERCUSSION) {
                self.voice_key_off(v);
            }
        }
    }

    /// `I_OPL_ResumeSong`
    pub fn resume(&mut self) {
        self.driver.paused = false;
    }

    /// `I_OPL_MusicIsPlaying`: also true after the end of a song that does not
    /// loop, until it is stopped.
    pub fn is_playing(&self) -> bool {
        self.song.is_some()
    }

    /// Whether the song starts again after its end.
    #[cfg(test)]
    pub(crate) fn is_looping(&self) -> Option<bool> {
        self.song.as_ref().map(|song| song.looping)
    }

    /// `I_OPL_SetMusicVolume`, 0 to 127.
    pub fn set_volume(&mut self, volume: u8) {
        let volume = u32::from(volume.min(127));
        if self.current_volume == volume {
            return;
        }
        self.current_volume = volume;
        for channel in 0..NUM_CHANNELS {
            let base = if channel == 15 { volume } else { self.channels[channel].volume_base };
            self.set_channel_volume(channel, base, false);
        }
    }

    // ---- songs ----

    fn restart_song(&mut self) {
        let Some(song) = &mut self.song else { return };
        let tracks = song.positions.len();
        song.running_tracks = tracks;
        song.positions.fill(0);
        self.start_volume = self.current_volume;
        for track in 0..tracks {
            self.schedule_track(track);
        }
        self.init_channels();
    }

    fn init_channels(&mut self) {
        self.channels = [Channel {
            instrument: 0,
            volume: self.current_volume.min(100),
            volume_base: 100,
            bend: 0,
        }; NUM_CHANNELS];
    }

    /// Wait for the next event of a track.
    fn schedule_track(&mut self, track: usize) {
        let Some(song) = &self.song else { return };
        let ticks = song.file.tracks[track].get(song.positions[track]).map_or(0, |e| e.delta_time);
        // A song without a time division makes the original divide by zero.
        let us = (u64::from(ticks) * u64::from(song.us_per_beat))
            .checked_div(u64::from(song.file.time_division))
            .unwrap_or(0);
        self.driver.set_callback(us, Callback::Track(track));
    }

    /// `TrackTimerCallback`
    fn track_event(&mut self, track: usize) {
        let Some(song) = &mut self.song else { return };
        let Some(&event) = song.file.tracks[track].get(song.positions[track]) else { return };
        song.positions[track] += 1;
        match event.kind {
            Kind::NoteOff { channel, key } => self.key_off(mus_channel(channel), key),
            // Volume 0 means key off.
            Kind::NoteOn { channel, key, volume: 0 } => self.key_off(mus_channel(channel), key),
            Kind::NoteOn { channel, key, volume } => self.key_on(mus_channel(channel), key, volume),
            Kind::Controller { channel, controller, value } => {
                let channel = mus_channel(channel);
                match controller {
                    CONTROLLER_VOLUME => self.set_channel_volume(channel, value.into(), true),
                    CONTROLLER_ALL_NOTES_OFF => self.all_notes_off(channel),
                    // Panning needs an OPL3.
                    _ => {}
                }
            }
            Kind::ProgramChange { channel, program } => {
                self.channels[mus_channel(channel)].instrument = program.into();
            }
            Kind::PitchBend { channel, bend } => self.pitch_bend(mus_channel(channel), bend),
            Kind::Tempo(tempo) => {
                self.driver.adjust_callbacks(song.us_per_beat as f32 / tempo as f32);
                song.us_per_beat = tempo;
            }
            Kind::EndOfTrack => {
                song.running_tracks = song.running_tracks.saturating_sub(1);
                // The 5 ms keep an empty song from restarting for ever.
                if song.running_tracks == 0 && song.looping {
                    self.driver.set_callback(5000, Callback::RestartSong);
                }
                return;
            }
            Kind::Other => {}
        }
        self.schedule_track(track);
    }

    // ---- channels ----

    fn key_on(&mut self, channel: usize, key: u8, volume: u8) {
        let (instrument, note) = if channel == 15 {
            if !(35..=81).contains(&key) {
                return;
            }
            (FIRST_PERCUSSION + usize::from(key - 35), 60)
        } else {
            (self.channels[channel].instrument, key)
        };
        if self.free.is_empty() {
            self.replace_existing_voice();
        }
        self.voice_key_on(channel, instrument, 0, note, key, volume);
        if self.instruments[instrument].flags & FLAG_TWO_VOICES != 0 {
            self.voice_key_on(channel, instrument, 1, note, key, volume);
        }
    }

    fn key_off(&mut self, channel: usize, key: u8) {
        self.release_voices(|v| v.channel == Some(channel) && v.key == key);
    }

    fn all_notes_off(&mut self, channel: usize) {
        self.release_voices(|v| v.channel == Some(channel));
    }

    fn release_voices(&mut self, which: impl Fn(&Voice) -> bool) {
        let mut i = 0;
        while i < self.allocated.len() {
            if which(&self.voices[self.allocated[i]]) {
                self.release_voice(i);
            } else {
                i += 1;
            }
        }
    }

    fn set_channel_volume(&mut self, channel: usize, volume: u32, clip_start: bool) {
        let mut limit = self.current_volume;
        if clip_start {
            limit = limit.min(self.start_volume);
        }
        self.channels[channel].volume_base = volume;
        self.channels[channel].volume = volume.min(limit);
        for v in 0..NUM_VOICES {
            if self.voices[v].channel == Some(channel) {
                self.set_voice_volume(v, self.voices[v].note_volume);
            }
        }
    }

    /// The voices of the channel also move to the end of the allocated list,
    /// which matters when one has to be replaced.
    fn pitch_bend(&mut self, channel: usize, bend: u8) {
        self.channels[channel].bend = i32::from(bend) - 64;
        let (updated, mut others): (Vec<usize>, Vec<usize>) =
            self.allocated.iter().partition(|&&v| self.voices[v].channel == Some(channel));
        for &v in &updated {
            self.update_voice_frequency(v);
        }
        others.extend(updated);
        self.allocated = others;
    }

    // ---- voices ----

    /// Free a voice for a new note: the last second voice of an instrument or
    /// the last one of the highest channel, whichever comes later.
    fn replace_existing_voice(&mut self) {
        let mut result = 0;
        for i in 0..self.allocated.len() {
            let voice = &self.voices[self.allocated[i]];
            if voice.instrument_voice != 0
                || voice.channel >= self.voices[self.allocated[result]].channel
            {
                result = i;
            }
        }
        self.release_voice(result);
    }

    /// `index` is a place in the allocated list.
    fn release_voice(&mut self, index: usize) {
        let v = self.allocated.remove(index);
        self.voice_key_off(v);
        self.voices[v].channel = None;
        self.voices[v].note = 0;
        self.free.push(v);
    }

    fn voice_key_off(&mut self, v: usize) {
        self.driver.write(FREQ_2 + v as u32, self.voices[v].freq >> 8);
    }

    /// Does nothing if no voice is free.
    fn voice_key_on(
        &mut self,
        channel: usize,
        instrument: usize,
        instrument_voice: usize,
        note: u8,
        key: u8,
        volume: u8,
    ) {
        if self.free.is_empty() {
            return;
        }
        let v = self.free.remove(0);
        self.allocated.push(v);
        let data = &self.instruments[instrument];
        let voice = &mut self.voices[v];
        voice.channel = Some(channel);
        voice.key = key;
        voice.note = if data.flags & FLAG_FIXED != 0 { data.fixed_note } else { note };
        self.set_voice_instrument(v, instrument, instrument_voice);
        self.set_voice_volume(v, volume);
        // This makes sure that the note is turned on.
        self.voices[v].freq = 0;
        self.update_voice_frequency(v);
    }

    fn voice_data(&self, v: usize) -> InstrumentVoice {
        let voice = &self.voices[v];
        self.instruments[voice.instrument.unwrap_or(0)].voices[voice.instrument_voice]
    }

    fn set_voice_instrument(&mut self, v: usize, instrument: usize, instrument_voice: usize) {
        let voice = &mut self.voices[v];
        if voice.instrument == Some(instrument) && voice.instrument_voice == instrument_voice {
            return;
        }
        voice.instrument = Some(instrument);
        voice.instrument_voice = instrument_voice;
        let data = self.voice_data(v);
        // Whatever is heard directly stays silent until the volume is set: the
        // carrier, and the modulator too if it does not modulate the carrier.
        let modulating = data.feedback & 1 == 0;
        self.voices[v].carrier_volume = self.load_operator(OPERATORS[1][v], &data.carrier, true);
        self.voices[v].modulator_volume =
            self.load_operator(OPERATORS[0][v], &data.modulator, !modulating);
        self.driver.write(FEEDBACK + v as u32, u32::from(data.feedback) | PAN_BOTH);
    }

    /// Returns the value of the level register.
    fn load_operator(&mut self, operator: u32, data: &Operator, silent: bool) -> u32 {
        let level = u32::from(data.scale | if silent { 0x3f } else { data.level });
        self.driver.write(LEVEL + operator, level);
        self.driver.write(TREMOLO + operator, data.tremolo.into());
        self.driver.write(ATTACK + operator, data.attack.into());
        self.driver.write(SUSTAIN + operator, data.sustain.into());
        self.driver.write(WAVEFORM + operator, data.waveform.into());
        level
    }

    fn set_voice_volume(&mut self, v: usize, volume: u8) {
        // Songs can hold values over 127, for which the original reads past the
        // end of the table.
        let mapping = |v: usize| u32::from(VOLUME_MAPPING[v.min(127)]);
        let data = self.voice_data(v);
        let voice = &mut self.voices[v];
        voice.note_volume = volume;
        let channel_volume = voice.channel.map_or(0, |c| self.channels[c].volume);
        let midi_volume = 2 * (mapping(channel_volume as usize) + 1);
        let full_volume = (mapping(volume.into()) * midi_volume) >> 9;
        let carrier_volume = 0x3f - full_volume;
        if carrier_volume == voice.carrier_volume & 0x3f {
            return;
        }
        voice.carrier_volume = carrier_volume | voice.carrier_volume & 0xc0;
        self.driver.write(LEVEL + OPERATORS[1][v], voice.carrier_volume);
        // If the modulator is heard directly, its volume changes too.
        if data.feedback & 1 != 0 && data.modulator.level != 0x3f {
            let level = u32::from(data.modulator.level).max(carrier_volume)
                | voice.modulator_volume & 0xc0;
            if level != voice.modulator_volume {
                voice.modulator_volume = level;
                let scale = u32::from(data.modulator.scale & 0xc0);
                self.driver.write(LEVEL + OPERATORS[0][v], level | scale);
            }
        }
    }

    fn update_voice_frequency(&mut self, v: usize) {
        let freq = self.frequency_for_voice(v);
        if self.voices[v].freq != freq {
            self.driver.write(FREQ_1 + v as u32, freq & 0xff);
            self.driver.write(FREQ_2 + v as u32, freq >> 8 | 0x20);
            self.voices[v].freq = freq;
        }
    }

    fn frequency_for_voice(&self, v: usize) -> u32 {
        let voice = &self.voices[v];
        let instrument = &self.instruments[voice.instrument.unwrap_or(0)];
        let mut note = i32::from(voice.note);
        if instrument.flags & FLAG_FIXED == 0 {
            note += i32::from(instrument.voices[voice.instrument_voice].base_note_offset);
        }
        while note < 0 {
            note += 12;
        }
        while note > 95 {
            note -= 12;
        }
        let mut index = 64 + 32 * note + voice.channel.map_or(0, |c| self.channels[c].bend);
        if voice.instrument_voice != 0 {
            index += i32::from(instrument.fine_tuning / 2) - 64;
        }
        let index = index.max(0) as usize;
        // The first seven notes use the start of the table; the others share
        // the rest, an octave each. The chip has no octave above 7.
        if index < 284 {
            return FREQUENCY_CURVE[index].into();
        }
        let octave = ((index - 284) / (12 * 32)).min(7) as u32;
        u32::from(FREQUENCY_CURVE[(index - 284) % (12 * 32) + 284]) | octave << 10
    }
}

/// MIDI has percussion on channel 9, MUS and DMX on channel 15.
fn mus_channel(midi_channel: u8) -> usize {
    match midi_channel {
        9 => 15,
        15 => 9,
        c => c.into(),
    }
}
