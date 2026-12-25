//! Nuked OPL3 1.8 (`opl/opl3.c`): the YMF262 emulator behind the FM music,
//! with its resampler and its delayed ("buffered") register writes.
//!
//! Copyright (C) 2013-2018 Alexey Khokholov (Nuke.YKT), GPL-2.0-or-later.
//!
//! The C code links operators with pointers to each other's outputs. Here
//! every value that can be pointed at lives in `Chip::signal`, and a link is an
//! index into it.

const RSM_FRAC: u32 = 10;
const WRITEBUF_SIZE: usize = 1024;
const WRITEBUF_DELAY: u64 = 2;
/// The rate at which the chip itself produces samples.
const NATIVE_RATE: u32 = 49716;

const SLOTS: usize = 36;
const CHANNELS: usize = 18;

/// Indices into `Chip::signal`: 36 slot outputs, 36 feedback values, a zero.
const ZERO: usize = 2 * SLOTS;
const fn out(slot: usize) -> usize {
    slot
}
const fn feedback(slot: usize) -> usize {
    SLOTS + slot
}

/// Bits of `Slot::key`: what holds the key down.
const KEY_NORM: u8 = 1;
const KEY_DRUM: u8 = 2;

/// Set in a buffered register number while the write is pending.
const PENDING: u16 = 0x200;

#[rustfmt::skip]
const LOGSIN: [u16; 256] = [
    0x859, 0x6c3, 0x607, 0x58b, 0x52e, 0x4e4, 0x4a6, 0x471,
    0x443, 0x41a, 0x3f5, 0x3d3, 0x3b5, 0x398, 0x37e, 0x365,
    0x34e, 0x339, 0x324, 0x311, 0x2ff, 0x2ed, 0x2dc, 0x2cd,
    0x2bd, 0x2af, 0x2a0, 0x293, 0x286, 0x279, 0x26d, 0x261,
    0x256, 0x24b, 0x240, 0x236, 0x22c, 0x222, 0x218, 0x20f,
    0x206, 0x1fd, 0x1f5, 0x1ec, 0x1e4, 0x1dc, 0x1d4, 0x1cd,
    0x1c5, 0x1be, 0x1b7, 0x1b0, 0x1a9, 0x1a2, 0x19b, 0x195,
    0x18f, 0x188, 0x182, 0x17c, 0x177, 0x171, 0x16b, 0x166,
    0x160, 0x15b, 0x155, 0x150, 0x14b, 0x146, 0x141, 0x13c,
    0x137, 0x133, 0x12e, 0x129, 0x125, 0x121, 0x11c, 0x118,
    0x114, 0x10f, 0x10b, 0x107, 0x103, 0x0ff, 0x0fb, 0x0f8,
    0x0f4, 0x0f0, 0x0ec, 0x0e9, 0x0e5, 0x0e2, 0x0de, 0x0db,
    0x0d7, 0x0d4, 0x0d1, 0x0cd, 0x0ca, 0x0c7, 0x0c4, 0x0c1,
    0x0be, 0x0bb, 0x0b8, 0x0b5, 0x0b2, 0x0af, 0x0ac, 0x0a9,
    0x0a7, 0x0a4, 0x0a1, 0x09f, 0x09c, 0x099, 0x097, 0x094,
    0x092, 0x08f, 0x08d, 0x08a, 0x088, 0x086, 0x083, 0x081,
    0x07f, 0x07d, 0x07a, 0x078, 0x076, 0x074, 0x072, 0x070,
    0x06e, 0x06c, 0x06a, 0x068, 0x066, 0x064, 0x062, 0x060,
    0x05e, 0x05c, 0x05b, 0x059, 0x057, 0x055, 0x053, 0x052,
    0x050, 0x04e, 0x04d, 0x04b, 0x04a, 0x048, 0x046, 0x045,
    0x043, 0x042, 0x040, 0x03f, 0x03e, 0x03c, 0x03b, 0x039,
    0x038, 0x037, 0x035, 0x034, 0x033, 0x031, 0x030, 0x02f,
    0x02e, 0x02d, 0x02b, 0x02a, 0x029, 0x028, 0x027, 0x026,
    0x025, 0x024, 0x023, 0x022, 0x021, 0x020, 0x01f, 0x01e,
    0x01d, 0x01c, 0x01b, 0x01a, 0x019, 0x018, 0x017, 0x017,
    0x016, 0x015, 0x014, 0x014, 0x013, 0x012, 0x011, 0x011,
    0x010, 0x00f, 0x00f, 0x00e, 0x00d, 0x00d, 0x00c, 0x00c,
    0x00b, 0x00a, 0x00a, 0x009, 0x009, 0x008, 0x008, 0x007,
    0x007, 0x007, 0x006, 0x006, 0x005, 0x005, 0x005, 0x004,
    0x004, 0x004, 0x003, 0x003, 0x003, 0x002, 0x002, 0x002,
    0x002, 0x001, 0x001, 0x001, 0x001, 0x001, 0x001, 0x001,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
];

#[rustfmt::skip]
const EXP: [u16; 256] = [
    0x7fa, 0x7f5, 0x7ef, 0x7ea, 0x7e4, 0x7df, 0x7da, 0x7d4,
    0x7cf, 0x7c9, 0x7c4, 0x7bf, 0x7b9, 0x7b4, 0x7ae, 0x7a9,
    0x7a4, 0x79f, 0x799, 0x794, 0x78f, 0x78a, 0x784, 0x77f,
    0x77a, 0x775, 0x770, 0x76a, 0x765, 0x760, 0x75b, 0x756,
    0x751, 0x74c, 0x747, 0x742, 0x73d, 0x738, 0x733, 0x72e,
    0x729, 0x724, 0x71f, 0x71a, 0x715, 0x710, 0x70b, 0x706,
    0x702, 0x6fd, 0x6f8, 0x6f3, 0x6ee, 0x6e9, 0x6e5, 0x6e0,
    0x6db, 0x6d6, 0x6d2, 0x6cd, 0x6c8, 0x6c4, 0x6bf, 0x6ba,
    0x6b5, 0x6b1, 0x6ac, 0x6a8, 0x6a3, 0x69e, 0x69a, 0x695,
    0x691, 0x68c, 0x688, 0x683, 0x67f, 0x67a, 0x676, 0x671,
    0x66d, 0x668, 0x664, 0x65f, 0x65b, 0x657, 0x652, 0x64e,
    0x649, 0x645, 0x641, 0x63c, 0x638, 0x634, 0x630, 0x62b,
    0x627, 0x623, 0x61e, 0x61a, 0x616, 0x612, 0x60e, 0x609,
    0x605, 0x601, 0x5fd, 0x5f9, 0x5f5, 0x5f0, 0x5ec, 0x5e8,
    0x5e4, 0x5e0, 0x5dc, 0x5d8, 0x5d4, 0x5d0, 0x5cc, 0x5c8,
    0x5c4, 0x5c0, 0x5bc, 0x5b8, 0x5b4, 0x5b0, 0x5ac, 0x5a8,
    0x5a4, 0x5a0, 0x59c, 0x599, 0x595, 0x591, 0x58d, 0x589,
    0x585, 0x581, 0x57e, 0x57a, 0x576, 0x572, 0x56f, 0x56b,
    0x567, 0x563, 0x560, 0x55c, 0x558, 0x554, 0x551, 0x54d,
    0x549, 0x546, 0x542, 0x53e, 0x53b, 0x537, 0x534, 0x530,
    0x52c, 0x529, 0x525, 0x522, 0x51e, 0x51b, 0x517, 0x514,
    0x510, 0x50c, 0x509, 0x506, 0x502, 0x4ff, 0x4fb, 0x4f8,
    0x4f4, 0x4f1, 0x4ed, 0x4ea, 0x4e7, 0x4e3, 0x4e0, 0x4dc,
    0x4d9, 0x4d6, 0x4d2, 0x4cf, 0x4cc, 0x4c8, 0x4c5, 0x4c2,
    0x4be, 0x4bb, 0x4b8, 0x4b5, 0x4b1, 0x4ae, 0x4ab, 0x4a8,
    0x4a4, 0x4a1, 0x49e, 0x49b, 0x498, 0x494, 0x491, 0x48e,
    0x48b, 0x488, 0x485, 0x482, 0x47e, 0x47b, 0x478, 0x475,
    0x472, 0x46f, 0x46c, 0x469, 0x466, 0x463, 0x460, 0x45d,
    0x45a, 0x457, 0x454, 0x451, 0x44e, 0x44b, 0x448, 0x445,
    0x442, 0x43f, 0x43c, 0x439, 0x436, 0x433, 0x430, 0x42d,
    0x42a, 0x428, 0x425, 0x422, 0x41f, 0x41c, 0x419, 0x416,
    0x414, 0x411, 0x40e, 0x40b, 0x408, 0x406, 0x403, 0x400,
];

/// Frequency multipliers, times 2.
const MULT: [u32; 16] = [1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 20, 24, 24, 30, 30];

const KSL: [i32; 16] = [0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64];
const KSL_SHIFT: [u32; 4] = [8, 1, 2, 0];

const EG_INCSTEP: [[u8; 4]; 4] = [[0, 0, 0, 0], [1, 0, 0, 0], [1, 0, 1, 0], [1, 1, 1, 0]];

/// First slot of each channel; the second is 3 further on.
const CHANNEL_SLOT: [usize; CHANNELS] = [
    0, 1, 2, 6, 7, 8, 12, 13, 14, 18, 19, 20, 24, 25, 26, 30, 31, 32,
];

/// The slot, within a register bank, that a register's low five bits name.
fn slot_of_register(low: usize) -> Option<usize> {
    match low {
        0x00..=0x05 => Some(low),
        0x08..=0x0d => Some(low - 2),
        0x10..=0x15 => Some(low - 4),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Eg {
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChType {
    TwoOp,
    /// First half of a four-operator pair.
    FourOp,
    /// Second half; its frequency and key follow the first.
    FourOp2,
    Drum,
}

#[derive(Debug, Clone, Copy)]
struct Slot {
    channel: usize,
    /// Signal that modulates the phase.
    modulator: usize,
    prev_out: i16,
    eg_rout: i16,
    eg_out: i16,
    eg_gen: Eg,
    eg_ksl: u8,
    tremolo: bool,
    vibrato: bool,
    /// Register 0x20 bit 5: hold at the sustain level.
    sustained: bool,
    ksr: bool,
    mult: u8,
    ksl: u8,
    tl: u8,
    ar: u8,
    dr: u8,
    sl: u8,
    rr: u8,
    waveform: u8,
    key: u8,
    pg_reset: bool,
    pg_phase: u32,
    pg_phase_out: u16,
}

#[derive(Debug, Clone, Copy)]
struct Channel {
    slots: [usize; 2],
    /// The other half in four-operator mode (channels 6-8 and 15-17 have none
    /// and never use it).
    pair: usize,
    /// Signals that are summed for the output.
    out: [usize; 4],
    chtype: ChType,
    f_num: u16,
    block: u8,
    fb: u8,
    con: u8,
    alg: u8,
    ksv: u8,
    /// Left and right output masks.
    pan: [i16; 2],
}

#[derive(Debug, Clone, Copy, Default)]
struct Write {
    time: u64,
    reg: u16,
    data: u8,
}

/// `opl3_chip`.
#[derive(Debug, Clone)]
pub struct Chip {
    channel: [Channel; CHANNELS],
    slot: [Slot; SLOTS],
    signal: [i16; 2 * SLOTS + 1],
    timer: u16,
    eg_timer: u64,
    eg_timerrem: bool,
    eg_state: u8,
    eg_add: u8,
    newm: bool,
    nts: u8,
    rhy: u8,
    vibpos: u8,
    vibshift: u8,
    tremolo: u8,
    tremolopos: u8,
    tremoloshift: u8,
    noise: u32,
    mixbuff: [i32; 2],
    rm_hh_bit2: u16,
    rm_hh_bit3: u16,
    rm_hh_bit7: u16,
    rm_hh_bit8: u16,
    rm_tc_bit3: u16,
    rm_tc_bit5: u16,

    rateratio: i32,
    samplecnt: i32,
    oldsamples: [i16; 2],
    samples: [i16; 2],

    writebuf_samplecnt: u64,
    writebuf_cur: usize,
    writebuf_last: usize,
    writebuf_lasttime: u64,
    writebuf: Vec<Write>,
}

fn calc_exp(level: u32) -> i16 {
    let level = level.min(0x1fff);
    ((u32::from(EXP[(level & 0xff) as usize]) << 1) >> (level >> 8)) as i16
}

/// `OPL3_EnvelopeCalcSin0` to `7`: one sample of a waveform.
fn waveform(wave: u8, phase: u16, envelope: i16) -> i16 {
    const SILENT: u16 = 0x1000;
    let phase = phase & 0x3ff;
    let second_half = phase & 0x200 != 0;
    // A half sine over 512 steps, and one twice as fast.
    let half_sine = || {
        let flip = if phase & 0x100 != 0 { 0xff } else { 0 };
        LOGSIN[usize::from((phase & 0xff) ^ flip)]
    };
    let fast_sine = || {
        let flip = if phase & 0x80 != 0 { 0xff } else { 0 };
        LOGSIN[usize::from(((phase ^ flip) << 1) & 0xff)]
    };
    let (level, negative) = match wave {
        0 => (half_sine(), second_half),
        1 => (if second_half { SILENT } else { half_sine() }, false),
        2 => (half_sine(), false),
        3 => (if phase & 0x100 != 0 { SILENT } else { half_sine() }, false),
        4 => (if second_half { SILENT } else { fast_sine() }, phase & 0x300 == 0x100),
        5 => (if second_half { SILENT } else { fast_sine() }, false),
        6 => (0, second_half),
        _ => {
            let p = if second_half { (phase & 0x1ff) ^ 0x1ff } else { phase };
            (p << 3, second_half)
        }
    };
    let v = calc_exp(u32::from(level) + (u32::from(envelope as u16) << 3));
    // The chip negates by inverting the bits.
    if negative {
        !v
    } else {
        v
    }
}

fn clip(sample: i32) -> i16 {
    sample.clamp(-32768, 32767) as i16
}

impl Chip {
    /// `OPL3_Reset`: a silent chip whose stream is resampled to `samplerate`.
    pub fn new(samplerate: u32) -> Chip {
        let slot = Slot {
            channel: 0,
            modulator: ZERO,
            prev_out: 0,
            eg_rout: 0x1ff,
            eg_out: 0x1ff,
            eg_gen: Eg::Release,
            eg_ksl: 0,
            tremolo: false,
            vibrato: false,
            sustained: false,
            ksr: false,
            mult: 0,
            ksl: 0,
            tl: 0,
            ar: 0,
            dr: 0,
            sl: 0,
            rr: 0,
            waveform: 0,
            key: 0,
            pg_reset: false,
            pg_phase: 0,
            pg_phase_out: 0,
        };
        let channel = Channel {
            slots: [0; 2],
            pair: 0,
            out: [ZERO; 4],
            chtype: ChType::TwoOp,
            f_num: 0,
            block: 0,
            fb: 0,
            con: 0,
            alg: 0,
            ksv: 0,
            pan: [-1; 2],
        };
        let mut chip = Chip {
            channel: [channel; CHANNELS],
            slot: [slot; SLOTS],
            signal: [0; 2 * SLOTS + 1],
            timer: 0,
            eg_timer: 0,
            eg_timerrem: false,
            eg_state: 0,
            eg_add: 0,
            newm: false,
            nts: 0,
            rhy: 0,
            vibpos: 0,
            vibshift: 1,
            tremolo: 0,
            tremolopos: 0,
            tremoloshift: 4,
            noise: 1,
            mixbuff: [0; 2],
            rm_hh_bit2: 0,
            rm_hh_bit3: 0,
            rm_hh_bit7: 0,
            rm_hh_bit8: 0,
            rm_tc_bit3: 0,
            rm_tc_bit5: 0,
            rateratio: (samplerate.wrapping_shl(RSM_FRAC) / NATIVE_RATE) as i32,
            samplecnt: 0,
            oldsamples: [0; 2],
            samples: [0; 2],
            writebuf_samplecnt: 0,
            writebuf_cur: 0,
            writebuf_last: 0,
            writebuf_lasttime: 0,
            writebuf: vec![Write::default(); WRITEBUF_SIZE],
        };
        for (c, &first) in CHANNEL_SLOT.iter().enumerate() {
            chip.channel[c].slots = [first, first + 3];
            chip.slot[first].channel = c;
            chip.slot[first + 3].channel = c;
            chip.channel[c].pair = match c % 9 {
                0..=2 => c + 3,
                3..=5 => c - 3,
                _ => c,
            };
            chip.setup_alg(c);
        }
        chip
    }

    // ---- envelope generator ----

    fn update_ksl(&mut self, s: usize) {
        let ch = &self.channel[self.slot[s].channel];
        let ksl = (KSL[usize::from(ch.f_num >> 6)] << 2) - ((8 - i32::from(ch.block)) << 5);
        self.slot[s].eg_ksl = ksl.max(0) as u8;
    }

    fn envelope_calc(&mut self, s: usize) {
        let tremolo = if self.slot[s].tremolo { self.tremolo } else { 0 };
        let ksv = self.channel[self.slot[s].channel].ksv;
        let slot = &mut self.slot[s];
        slot.eg_out = slot.eg_rout
            + (i16::from(slot.tl) << 2)
            + (i32::from(slot.eg_ksl) >> KSL_SHIFT[usize::from(slot.ksl)]) as i16
            + i16::from(tremolo);
        let reset = slot.key != 0 && slot.eg_gen == Eg::Release;
        let reg_rate = match slot.eg_gen {
            _ if reset => slot.ar,
            Eg::Attack => slot.ar,
            Eg::Decay => slot.dr,
            Eg::Sustain if slot.sustained => 0,
            Eg::Sustain | Eg::Release => slot.rr,
        };
        slot.pg_reset = reset;
        let ks = if slot.ksr { ksv } else { ksv >> 2 };
        let rate = ks + (reg_rate << 2);
        let rate_hi = (rate >> 2).min(0x0f);
        let rate_lo = rate & 3;
        let mut shift = 0;
        if reg_rate != 0 {
            if rate_hi < 12 {
                if self.eg_state != 0 {
                    shift = match rate_hi + self.eg_add {
                        12 => 1,
                        13 => (rate_lo >> 1) & 1,
                        14 => rate_lo & 1,
                        _ => 0,
                    };
                }
            } else {
                shift = (rate_hi & 3)
                    + EG_INCSTEP[usize::from(rate_lo)][usize::from(self.timer & 3)];
                if shift & 4 != 0 {
                    shift = 3;
                }
                if shift == 0 {
                    shift = self.eg_state;
                }
            }
        }
        let mut eg_rout = slot.eg_rout;
        let mut eg_inc = 0;
        // Instant attack
        if reset && rate_hi == 0x0f {
            eg_rout = 0;
        }
        // Envelope off
        let eg_off = slot.eg_rout & 0x1f8 == 0x1f8;
        if slot.eg_gen != Eg::Attack && !reset && eg_off {
            eg_rout = 0x1ff;
        }
        let falling = !eg_off && !reset && shift > 0;
        match slot.eg_gen {
            Eg::Attack => {
                if slot.eg_rout == 0 {
                    slot.eg_gen = Eg::Decay;
                } else if slot.key != 0 && shift > 0 && rate_hi != 0x0f {
                    eg_inc = ((!i32::from(slot.eg_rout) << shift) >> 4) as i16;
                }
            }
            Eg::Decay => {
                if slot.eg_rout >> 4 == i16::from(slot.sl) {
                    slot.eg_gen = Eg::Sustain;
                } else if falling {
                    eg_inc = 1 << (shift - 1);
                }
            }
            Eg::Sustain | Eg::Release => {
                if falling {
                    eg_inc = 1 << (shift - 1);
                }
            }
        }
        slot.eg_rout = (eg_rout + eg_inc) & 0x1ff;
        if reset {
            slot.eg_gen = Eg::Attack;
        }
        // Key off
        if slot.key == 0 {
            slot.eg_gen = Eg::Release;
        }
    }

    fn set_key(&mut self, s: usize, by: u8, on: bool) {
        if on {
            self.slot[s].key |= by;
        } else {
            self.slot[s].key &= !by;
        }
    }

    // ---- phase generator ----

    fn phase_generate(&mut self, s: usize) {
        let slot = &mut self.slot[s];
        let ch = &self.channel[slot.channel];
        let mut f_num = ch.f_num;
        if slot.vibrato {
            let mut range = (f_num >> 7) & 7;
            if self.vibpos & 3 == 0 {
                range = 0;
            } else if self.vibpos & 1 != 0 {
                range >>= 1;
            }
            range >>= self.vibshift;
            f_num = if self.vibpos & 4 != 0 {
                f_num.wrapping_sub(range)
            } else {
                f_num.wrapping_add(range)
            };
        }
        let basefreq = (u32::from(f_num) << ch.block) >> 1;
        let phase = (slot.pg_phase >> 9) as u16;
        if slot.pg_reset {
            slot.pg_phase = 0;
        }
        let step = (basefreq * MULT[usize::from(slot.mult)]) >> 1;
        slot.pg_phase = slot.pg_phase.wrapping_add(step);
        slot.pg_phase_out = phase;

        // Rhythm mode. Slots: 13 hi-hat, 16 snare drum, 17 top cymbal.
        let rhythm = self.rhy & 0x20 != 0;
        let noise_bit = (self.noise & 1) as u16;
        if s == 13 {
            self.rm_hh_bit2 = (phase >> 2) & 1;
            self.rm_hh_bit3 = (phase >> 3) & 1;
            self.rm_hh_bit7 = (phase >> 7) & 1;
            self.rm_hh_bit8 = (phase >> 8) & 1;
        }
        if s == 17 && rhythm {
            self.rm_tc_bit3 = (phase >> 3) & 1;
            self.rm_tc_bit5 = (phase >> 5) & 1;
        }
        if rhythm {
            let rm_xor = (self.rm_hh_bit2 ^ self.rm_hh_bit7)
                | (self.rm_hh_bit3 ^ self.rm_tc_bit5)
                | (self.rm_tc_bit3 ^ self.rm_tc_bit5);
            match s {
                13 => {
                    let low = if rm_xor ^ noise_bit != 0 { 0xd0 } else { 0x34 };
                    slot.pg_phase_out = (rm_xor << 9) | low;
                }
                16 => {
                    slot.pg_phase_out =
                        (self.rm_hh_bit8 << 9) | ((self.rm_hh_bit8 ^ noise_bit) << 8);
                }
                17 => slot.pg_phase_out = (rm_xor << 9) | 0x80,
                _ => {}
            }
        }
        let n_bit = ((self.noise >> 14) ^ self.noise) & 1;
        self.noise = (self.noise >> 1) | (n_bit << 22);
    }

    // ---- slot ----

    fn slot_write(&mut self, s: usize, group: u8, v: u8) {
        let newm = self.newm;
        let slot = &mut self.slot[s];
        match group {
            0x20 => {
                slot.tremolo = v & 0x80 != 0;
                slot.vibrato = v & 0x40 != 0;
                slot.sustained = v & 0x20 != 0;
                slot.ksr = v & 0x10 != 0;
                slot.mult = v & 0x0f;
            }
            0x40 => {
                slot.ksl = v >> 6;
                slot.tl = v & 0x3f;
                self.update_ksl(s);
            }
            0x60 => {
                slot.ar = v >> 4;
                slot.dr = v & 0x0f;
            }
            0x80 => {
                slot.sl = if v >> 4 == 0x0f { 0x1f } else { v >> 4 };
                slot.rr = v & 0x0f;
            }
            _ => slot.waveform = v & if newm { 7 } else { 3 },
        }
    }

    /// Feedback, envelope, phase and output of one slot for one sample.
    fn slot_step(&mut self, s: usize) {
        let fb = self.channel[self.slot[s].channel].fb;
        let last = self.signal[out(s)];
        self.signal[feedback(s)] = if fb != 0 {
            ((i32::from(self.slot[s].prev_out) + i32::from(last)) >> (9 - fb)) as i16
        } else {
            0
        };
        self.slot[s].prev_out = last;
        self.envelope_calc(s);
        self.phase_generate(s);
        let slot = &self.slot[s];
        let phase = slot.pg_phase_out.wrapping_add(self.signal[slot.modulator] as u16);
        self.signal[out(s)] = waveform(slot.waveform, phase, slot.eg_out);
    }

    // ---- channel ----

    fn update_rhythm(&mut self, v: u8) {
        self.rhy = v & 0x3f;
        if self.rhy & 0x20 == 0 {
            for c in 6..9 {
                self.channel[c].chtype = ChType::TwoOp;
                self.setup_alg(c);
                for s in self.channel[c].slots {
                    self.set_key(s, KEY_DRUM, false);
                }
            }
            return;
        }
        let [bd0, bd1] = self.channel[6].slots;
        let [hh, sd] = self.channel[7].slots;
        let [tom, tc] = self.channel[8].slots;
        self.channel[6].out = [out(bd1), out(bd1), ZERO, ZERO];
        self.channel[7].out = [out(hh), out(hh), out(sd), out(sd)];
        self.channel[8].out = [out(tom), out(tom), out(tc), out(tc)];
        for c in 6..9 {
            self.channel[c].chtype = ChType::Drum;
            self.setup_alg(c);
        }
        for (s, bit) in [(hh, 0x01), (tc, 0x02), (tom, 0x04), (sd, 0x08), (bd0, 0x10), (bd1, 0x10)] {
            self.set_key(s, KEY_DRUM, v & bit != 0);
        }
    }

    /// Registers 0xa0 and 0xb0: frequency number and octave.
    fn set_frequency(&mut self, c: usize, f_num: u16, block: u8) {
        let ch = &mut self.channel[c];
        ch.f_num = f_num;
        ch.block = block;
        ch.ksv = (block << 1) | ((f_num >> (9 - self.nts)) & 1) as u8;
        for s in ch.slots {
            self.update_ksl(s);
        }
    }

    fn write_frequency(&mut self, c: usize, f_num: u16, block: Option<u8>) {
        let ch = self.channel[c];
        if self.newm && ch.chtype == ChType::FourOp2 {
            return;
        }
        self.set_frequency(c, f_num, block.unwrap_or(ch.block));
        if self.newm && ch.chtype == ChType::FourOp {
            // 0xa0 copies the frequency and key scale value, but not the block.
            let ksv = self.channel[c].ksv;
            let pair_block = block.unwrap_or(self.channel[ch.pair].block);
            self.set_frequency(ch.pair, f_num, pair_block);
            self.channel[ch.pair].ksv = ksv;
        }
    }

    /// `OPL3_ChannelSetupAlg`: who modulates whom, and who is heard.
    fn setup_alg(&mut self, c: usize) {
        let ch = self.channel[c];
        let [s0, s1] = ch.slots;
        if ch.chtype == ChType::Drum {
            if c == 7 || c == 8 {
                self.slot[s0].modulator = ZERO;
                self.slot[s1].modulator = ZERO;
            } else {
                self.slot[s0].modulator = feedback(s0);
                self.slot[s1].modulator = if ch.alg & 1 == 0 { out(s0) } else { ZERO };
            }
            return;
        }
        if ch.alg & 8 != 0 {
            return;
        }
        if ch.alg & 4 != 0 {
            // The pair's slots come first in the chain.
            let [p0, p1] = self.channel[ch.pair].slots;
            self.channel[ch.pair].out = [ZERO; 4];
            let (mods, outs) = match ch.alg & 3 {
                0 => ([out(p0), out(p1), out(s0)], [out(s1), ZERO, ZERO, ZERO]),
                1 => ([out(p0), ZERO, out(s0)], [out(p1), out(s1), ZERO, ZERO]),
                2 => ([ZERO, out(p1), out(s0)], [out(p0), out(s1), ZERO, ZERO]),
                _ => ([ZERO, out(p1), ZERO], [out(p0), out(s0), out(s1), ZERO]),
            };
            self.slot[p0].modulator = feedback(p0);
            self.slot[p1].modulator = mods[0];
            self.slot[s0].modulator = mods[1];
            self.slot[s1].modulator = mods[2];
            self.channel[c].out = outs;
        } else {
            self.slot[s0].modulator = feedback(s0);
            if ch.alg & 1 == 0 {
                self.slot[s1].modulator = out(s0);
                self.channel[c].out = [out(s1), ZERO, ZERO, ZERO];
            } else {
                self.slot[s1].modulator = ZERO;
                self.channel[c].out = [out(s0), out(s1), ZERO, ZERO];
            }
        }
    }

    fn write_c0(&mut self, c: usize, v: u8) {
        let pair = self.channel[c].pair;
        let con = v & 1;
        self.channel[c].fb = (v & 0x0e) >> 1;
        self.channel[c].con = con;
        self.channel[c].alg = con;
        match self.channel[c].chtype {
            ChType::FourOp if self.newm => {
                self.channel[pair].alg = 4 | (con << 1) | self.channel[pair].con;
                self.channel[c].alg = 8;
                self.setup_alg(pair);
            }
            ChType::FourOp2 if self.newm => {
                self.channel[c].alg = 4 | (self.channel[pair].con << 1) | con;
                self.channel[pair].alg = 8;
                self.setup_alg(c);
            }
            _ => self.setup_alg(c),
        }
        let mask = |bit: u8| if !self.newm || v & bit != 0 { -1 } else { 0 };
        self.channel[c].pan = [mask(0x10), mask(0x20)];
    }

    fn channel_key(&mut self, c: usize, on: bool) {
        let ch = self.channel[c];
        if self.newm && ch.chtype == ChType::FourOp2 {
            return;
        }
        for s in ch.slots {
            self.set_key(s, KEY_NORM, on);
        }
        if self.newm && ch.chtype == ChType::FourOp {
            for s in self.channel[ch.pair].slots {
                self.set_key(s, KEY_NORM, on);
            }
        }
    }

    fn set_four_op(&mut self, v: u8) {
        for (bit, c) in [0, 1, 2, 9, 10, 11].into_iter().enumerate() {
            let (first, second) = if (v >> bit) & 1 != 0 {
                (ChType::FourOp, ChType::FourOp2)
            } else {
                (ChType::TwoOp, ChType::TwoOp)
            };
            self.channel[c].chtype = first;
            self.channel[c + 3].chtype = second;
        }
    }

    // ---- the chip ----

    fn mix(&self, side: usize) -> i32 {
        self.channel
            .iter()
            .map(|ch| {
                let sum = ch.out.iter().fold(0i16, |a, &i| a.wrapping_add(self.signal[i]));
                i32::from(sum & ch.pan[side])
            })
            .sum()
    }

    /// `OPL3_Generate`: one stereo sample at the chip's own rate. The right
    /// side is heard one sample late, and both sides are mixed while part of
    /// the slots still hold their previous output.
    pub fn generate(&mut self) -> [i16; 2] {
        let right = clip(self.mixbuff[1]);
        (0..15).for_each(|s| self.slot_step(s));
        self.mixbuff[0] = self.mix(0);
        (15..18).for_each(|s| self.slot_step(s));
        let left = clip(self.mixbuff[0]);
        (18..33).for_each(|s| self.slot_step(s));
        self.mixbuff[1] = self.mix(1);
        (33..36).for_each(|s| self.slot_step(s));

        if self.timer & 0x3f == 0x3f {
            self.tremolopos = (self.tremolopos + 1) % 210;
        }
        let height = self.tremolopos.min(210 - self.tremolopos);
        self.tremolo = height >> self.tremoloshift;
        if self.timer & 0x3ff == 0x3ff {
            self.vibpos = (self.vibpos + 1) & 7;
        }
        self.timer = self.timer.wrapping_add(1);

        // eg_timer has 36 bits.
        self.eg_add = match self.eg_timer.trailing_zeros() {
            n @ 0..=12 => n as u8 + 1,
            _ => 0,
        };
        if self.eg_timerrem || self.eg_state != 0 {
            if self.eg_timer == 0xf_ffff_ffff {
                self.eg_timer = 0;
                self.eg_timerrem = true;
            } else {
                self.eg_timer += 1;
                self.eg_timerrem = false;
            }
        }
        self.eg_state ^= 1;

        loop {
            let w = self.writebuf[self.writebuf_cur];
            if w.time > self.writebuf_samplecnt || w.reg & PENDING == 0 {
                break;
            }
            self.writebuf[self.writebuf_cur].reg &= 0x1ff;
            self.write_reg(w.reg & 0x1ff, w.data);
            self.writebuf_cur = (self.writebuf_cur + 1) % WRITEBUF_SIZE;
        }
        self.writebuf_samplecnt += 1;
        [left, right]
    }

    /// `OPL3_GenerateResampled`: one stereo sample at the output rate.
    pub fn generate_resampled(&mut self) -> [i16; 2] {
        while self.samplecnt >= self.rateratio {
            self.oldsamples = self.samples;
            self.samples = self.generate();
            self.samplecnt -= self.rateratio;
        }
        let blend = |i: usize| {
            let old = i32::from(self.oldsamples[i]).wrapping_mul(self.rateratio - self.samplecnt);
            let new = i32::from(self.samples[i]).wrapping_mul(self.samplecnt);
            (old.wrapping_add(new) / self.rateratio) as i16
        };
        let sample = [blend(0), blend(1)];
        self.samplecnt += 1 << RSM_FRAC;
        sample
    }

    /// `OPL3_GenerateStream`: fill `buf` with interleaved stereo samples.
    pub fn generate_stream(&mut self, buf: &mut [i16]) {
        for frame in buf.chunks_exact_mut(2) {
            frame.copy_from_slice(&self.generate_resampled());
        }
    }

    /// `OPL3_WriteReg`: write a register (bit 8 selects the bank) at once.
    pub fn write_reg(&mut self, reg: u16, v: u8) {
        let high = usize::from((reg >> 8) & 1);
        let regm = (reg & 0xff) as u8;
        let c = 9 * high + usize::from(regm & 0x0f);
        let is_channel = regm & 0x0f < 9;
        match regm & 0xf0 {
            0x00 => match (high, regm) {
                (1, 0x04) => self.set_four_op(v),
                (1, 0x05) => self.newm = v & 1 != 0,
                (0, 0x08) => self.nts = (v >> 6) & 1,
                _ => {}
            },
            0x20..=0x90 | 0xe0 | 0xf0 => {
                if let Some(s) = slot_of_register(usize::from(regm & 0x1f)) {
                    self.slot_write(18 * high + s, regm & 0xe0, v);
                }
            }
            0xa0 if is_channel => {
                let f_num = (self.channel[c].f_num & 0x300) | u16::from(v);
                self.write_frequency(c, f_num, None);
            }
            0xb0 if regm == 0xbd && high == 0 => {
                self.tremoloshift = (((v >> 7) ^ 1) << 1) + 2;
                self.vibshift = ((v >> 6) & 1) ^ 1;
                self.update_rhythm(v);
            }
            0xb0 if is_channel => {
                let f_num = (self.channel[c].f_num & 0xff) | (u16::from(v & 3) << 8);
                self.write_frequency(c, f_num, Some((v >> 2) & 7));
                self.channel_key(c, v & 0x20 != 0);
            }
            0xc0 if is_channel => self.write_c0(c, v),
            _ => {}
        }
    }

    /// `OPL3_WriteRegBuffered`: queue a write, at least two chip samples after
    /// the one before. A full queue applies its oldest write early.
    pub fn write_reg_buffered(&mut self, reg: u16, v: u8) {
        let last = self.writebuf_last;
        let next = (last + 1) % WRITEBUF_SIZE;
        let oldest = self.writebuf[last];
        if oldest.reg & PENDING != 0 {
            self.write_reg(oldest.reg & 0x1ff, oldest.data);
            self.writebuf_cur = next;
            self.writebuf_samplecnt = oldest.time;
        }
        let time = (self.writebuf_lasttime + WRITEBUF_DELAY).max(self.writebuf_samplecnt);
        self.writebuf[last] = Write { time, reg: reg | PENDING, data: v };
        self.writebuf_lasttime = time;
        self.writebuf_last = next;
    }
}
