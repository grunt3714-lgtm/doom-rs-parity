//! The names of all music and sound effects, and how important each effect is
//! (`sounds.c`). These are the values before the game data's patch; use the copy
//! in `defs::Defs`.

// Music numbers.
pub const MUS_NONE: usize = 0;
pub const MUS_E1M1: usize = 1;
pub const MUS_E1M2: usize = 2;
pub const MUS_E1M3: usize = 3;
pub const MUS_E1M4: usize = 4;
pub const MUS_E1M5: usize = 5;
pub const MUS_E1M6: usize = 6;
pub const MUS_E1M7: usize = 7;
pub const MUS_E1M8: usize = 8;
pub const MUS_E1M9: usize = 9;
pub const MUS_E2M1: usize = 10;
pub const MUS_E2M2: usize = 11;
pub const MUS_E2M3: usize = 12;
pub const MUS_E2M4: usize = 13;
pub const MUS_E2M5: usize = 14;
pub const MUS_E2M6: usize = 15;
pub const MUS_E2M7: usize = 16;
pub const MUS_E2M8: usize = 17;
pub const MUS_E2M9: usize = 18;
pub const MUS_E3M1: usize = 19;
pub const MUS_E3M2: usize = 20;
pub const MUS_E3M3: usize = 21;
pub const MUS_E3M4: usize = 22;
pub const MUS_E3M5: usize = 23;
pub const MUS_E3M6: usize = 24;
pub const MUS_E3M7: usize = 25;
pub const MUS_E3M8: usize = 26;
pub const MUS_E3M9: usize = 27;
pub const MUS_INTER: usize = 28;
pub const MUS_INTRO: usize = 29;
pub const MUS_BUNNY: usize = 30;
pub const MUS_VICTOR: usize = 31;
pub const MUS_INTROA: usize = 32;
pub const MUS_RUNNIN: usize = 33;
pub const MUS_STALKS: usize = 34;
pub const MUS_COUNTD: usize = 35;
pub const MUS_BETWEE: usize = 36;
pub const MUS_DOOM: usize = 37;
pub const MUS_THE_DA: usize = 38;
pub const MUS_SHAWN: usize = 39;
pub const MUS_DDTBLU: usize = 40;
pub const MUS_IN_CIT: usize = 41;
pub const MUS_DEAD: usize = 42;
pub const MUS_STLKS2: usize = 43;
pub const MUS_THEDA2: usize = 44;
pub const MUS_DOOM2: usize = 45;
pub const MUS_DDTBL2: usize = 46;
pub const MUS_RUNNI2: usize = 47;
pub const MUS_DEAD2: usize = 48;
pub const MUS_STLKS3: usize = 49;
pub const MUS_ROMERO: usize = 50;
pub const MUS_SHAWN2: usize = 51;
pub const MUS_MESSAG: usize = 52;
pub const MUS_COUNT2: usize = 53;
pub const MUS_DDTBL3: usize = 54;
pub const MUS_AMPIE: usize = 55;
pub const MUS_THEDA3: usize = 56;
pub const MUS_ADRIAN: usize = 57;
pub const MUS_MESSG2: usize = 58;
pub const MUS_ROMER2: usize = 59;
pub const MUS_TENSE: usize = 60;
pub const MUS_SHAWN3: usize = 61;
pub const MUS_OPENIN: usize = 62;
pub const MUS_EVIL: usize = 63;
pub const MUS_ULTIMA: usize = 64;
pub const MUS_READ_M: usize = 65;
pub const MUS_DM2TTL: usize = 66;
pub const MUS_DM2INT: usize = 67;
pub const NUMMUSIC: usize = 68;

// Sound effect numbers. `i32`, like the fields of the tables that hold them.
pub const SFX_NONE: i32 = 0;
pub const SFX_PISTOL: i32 = 1;
pub const SFX_SHOTGN: i32 = 2;
pub const SFX_SGCOCK: i32 = 3;
pub const SFX_DSHTGN: i32 = 4;
pub const SFX_DBOPN: i32 = 5;
pub const SFX_DBCLS: i32 = 6;
pub const SFX_DBLOAD: i32 = 7;
pub const SFX_PLASMA: i32 = 8;
pub const SFX_BFG: i32 = 9;
pub const SFX_SAWUP: i32 = 10;
pub const SFX_SAWIDL: i32 = 11;
pub const SFX_SAWFUL: i32 = 12;
pub const SFX_SAWHIT: i32 = 13;
pub const SFX_RLAUNC: i32 = 14;
pub const SFX_RXPLOD: i32 = 15;
pub const SFX_FIRSHT: i32 = 16;
pub const SFX_FIRXPL: i32 = 17;
pub const SFX_PSTART: i32 = 18;
pub const SFX_PSTOP: i32 = 19;
pub const SFX_DOROPN: i32 = 20;
pub const SFX_DORCLS: i32 = 21;
pub const SFX_STNMOV: i32 = 22;
pub const SFX_SWTCHN: i32 = 23;
pub const SFX_SWTCHX: i32 = 24;
pub const SFX_PLPAIN: i32 = 25;
pub const SFX_DMPAIN: i32 = 26;
pub const SFX_POPAIN: i32 = 27;
pub const SFX_VIPAIN: i32 = 28;
pub const SFX_MNPAIN: i32 = 29;
pub const SFX_PEPAIN: i32 = 30;
pub const SFX_SLOP: i32 = 31;
pub const SFX_ITEMUP: i32 = 32;
pub const SFX_WPNUP: i32 = 33;
pub const SFX_OOF: i32 = 34;
pub const SFX_TELEPT: i32 = 35;
pub const SFX_POSIT1: i32 = 36;
pub const SFX_POSIT2: i32 = 37;
pub const SFX_POSIT3: i32 = 38;
pub const SFX_BGSIT1: i32 = 39;
pub const SFX_BGSIT2: i32 = 40;
pub const SFX_SGTSIT: i32 = 41;
pub const SFX_CACSIT: i32 = 42;
pub const SFX_BRSSIT: i32 = 43;
pub const SFX_CYBSIT: i32 = 44;
pub const SFX_SPISIT: i32 = 45;
pub const SFX_BSPSIT: i32 = 46;
pub const SFX_KNTSIT: i32 = 47;
pub const SFX_VILSIT: i32 = 48;
pub const SFX_MANSIT: i32 = 49;
pub const SFX_PESIT: i32 = 50;
pub const SFX_SKLATK: i32 = 51;
pub const SFX_SGTATK: i32 = 52;
pub const SFX_SKEPCH: i32 = 53;
pub const SFX_VILATK: i32 = 54;
pub const SFX_CLAW: i32 = 55;
pub const SFX_SKESWG: i32 = 56;
pub const SFX_PLDETH: i32 = 57;
pub const SFX_PDIEHI: i32 = 58;
pub const SFX_PODTH1: i32 = 59;
pub const SFX_PODTH2: i32 = 60;
pub const SFX_PODTH3: i32 = 61;
pub const SFX_BGDTH1: i32 = 62;
pub const SFX_BGDTH2: i32 = 63;
pub const SFX_SGTDTH: i32 = 64;
pub const SFX_CACDTH: i32 = 65;
pub const SFX_SKLDTH: i32 = 66;
pub const SFX_BRSDTH: i32 = 67;
pub const SFX_CYBDTH: i32 = 68;
pub const SFX_SPIDTH: i32 = 69;
pub const SFX_BSPDTH: i32 = 70;
pub const SFX_VILDTH: i32 = 71;
pub const SFX_KNTDTH: i32 = 72;
pub const SFX_PEDTH: i32 = 73;
pub const SFX_SKEDTH: i32 = 74;
pub const SFX_POSACT: i32 = 75;
pub const SFX_BGACT: i32 = 76;
pub const SFX_DMACT: i32 = 77;
pub const SFX_BSPACT: i32 = 78;
pub const SFX_BSPWLK: i32 = 79;
pub const SFX_VILACT: i32 = 80;
pub const SFX_NOWAY: i32 = 81;
pub const SFX_BAREXP: i32 = 82;
pub const SFX_PUNCH: i32 = 83;
pub const SFX_HOOF: i32 = 84;
pub const SFX_METAL: i32 = 85;
pub const SFX_CHGUN: i32 = 86;
pub const SFX_TINK: i32 = 87;
pub const SFX_BDOPN: i32 = 88;
pub const SFX_BDCLS: i32 = 89;
pub const SFX_ITMBK: i32 = 90;
pub const SFX_FLAME: i32 = 91;
pub const SFX_FLAMST: i32 = 92;
pub const SFX_GETPOW: i32 = 93;
pub const SFX_BOSPIT: i32 = 94;
pub const SFX_BOSCUB: i32 = 95;
pub const SFX_BOSSIT: i32 = 96;
pub const SFX_BOSPN: i32 = 97;
pub const SFX_BOSDTH: i32 = 98;
pub const SFX_MANATK: i32 = 99;
pub const SFX_MANDTH: i32 = 100;
pub const SFX_SSSIT: i32 = 101;
pub const SFX_SSDTH: i32 = 102;
pub const SFX_KEENPN: i32 = 103;
pub const SFX_KEENDT: i32 = 104;
pub const SFX_SKEACT: i32 = 105;
pub const SFX_SKESIT: i32 = 106;
pub const SFX_SKEATK: i32 = 107;
pub const SFX_RADIO: i32 = 108;
pub const NUMSFX: usize = 109;

/// The part of `sfxinfo_t` that is a table; the rest belongs to the mixer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SfxInfo {
    /// The lump is this with "ds" in front.
    pub name: &'static str,
    /// A lower number is more important.
    pub priority: i32,
    /// The effect whose sound is played instead, with `pitch` and `volume`.
    pub link: Option<usize>,
    pub pitch: i32,
    pub volume: i32,
}

const fn sound(name: &'static str, priority: i32) -> SfxInfo {
    SfxInfo {
        name,
        priority,
        link: None,
        pitch: -1,
        volume: -1,
    }
}

/// Lump names without the "d_" in front (`S_music`). `MUS_NONE` has none.
#[rustfmt::skip]
pub const S_MUSIC: [&str; NUMMUSIC] = [
    "", "e1m1", "e1m2", "e1m3", "e1m4", "e1m5", "e1m6", "e1m7",
    "e1m8", "e1m9", "e2m1", "e2m2", "e2m3", "e2m4", "e2m5", "e2m6",
    "e2m7", "e2m8", "e2m9", "e3m1", "e3m2", "e3m3", "e3m4", "e3m5",
    "e3m6", "e3m7", "e3m8", "e3m9", "inter", "intro", "bunny", "victor",
    "introa", "runnin", "stalks", "countd", "betwee", "doom", "the_da", "shawn",
    "ddtblu", "in_cit", "dead", "stlks2", "theda2", "doom2", "ddtbl2", "runni2",
    "dead2", "stlks3", "romero", "shawn2", "messag", "count2", "ddtbl3", "ampie",
    "theda3", "adrian", "messg2", "romer2", "tense", "shawn3", "openin", "evil",
    "ultima", "read_m", "dm2ttl", "dm2int",
];

/// `S_sfx`
pub const S_SFX: [SfxInfo; NUMSFX] = [
    sound("none", 0),
    sound("pistol", 64),
    sound("shotgn", 64),
    sound("sgcock", 64),
    sound("dshtgn", 64),
    sound("dbopn", 64),
    sound("dbcls", 64),
    sound("dbload", 64),
    sound("plasma", 64),
    sound("bfg", 64),
    sound("sawup", 64),
    sound("sawidl", 118),
    sound("sawful", 64),
    sound("sawhit", 64),
    sound("rlaunc", 64),
    sound("rxplod", 70),
    sound("firsht", 70),
    sound("firxpl", 70),
    sound("pstart", 100),
    sound("pstop", 100),
    sound("doropn", 100),
    sound("dorcls", 100),
    sound("stnmov", 119),
    sound("swtchn", 78),
    sound("swtchx", 78),
    sound("plpain", 96),
    sound("dmpain", 96),
    sound("popain", 96),
    sound("vipain", 96),
    sound("mnpain", 96),
    sound("pepain", 96),
    sound("slop", 78),
    sound("itemup", 78),
    sound("wpnup", 78),
    sound("oof", 96),
    sound("telept", 32),
    sound("posit1", 98),
    sound("posit2", 98),
    sound("posit3", 98),
    sound("bgsit1", 98),
    sound("bgsit2", 98),
    sound("sgtsit", 98),
    sound("cacsit", 98),
    sound("brssit", 94),
    sound("cybsit", 92),
    sound("spisit", 90),
    sound("bspsit", 90),
    sound("kntsit", 90),
    sound("vilsit", 90),
    sound("mansit", 90),
    sound("pesit", 90),
    sound("sklatk", 70),
    sound("sgtatk", 70),
    sound("skepch", 70),
    sound("vilatk", 70),
    sound("claw", 70),
    sound("skeswg", 70),
    sound("pldeth", 32),
    sound("pdiehi", 32),
    sound("podth1", 70),
    sound("podth2", 70),
    sound("podth3", 70),
    sound("bgdth1", 70),
    sound("bgdth2", 70),
    sound("sgtdth", 70),
    sound("cacdth", 70),
    sound("skldth", 70),
    sound("brsdth", 32),
    sound("cybdth", 32),
    sound("spidth", 32),
    sound("bspdth", 32),
    sound("vildth", 32),
    sound("kntdth", 32),
    sound("pedth", 32),
    sound("skedth", 32),
    sound("posact", 120),
    sound("bgact", 120),
    sound("dmact", 120),
    sound("bspact", 100),
    sound("bspwlk", 100),
    sound("vilact", 100),
    sound("noway", 78),
    sound("barexp", 60),
    sound("punch", 64),
    sound("hoof", 70),
    sound("metal", 70),
    SfxInfo {
        name: "chgun",
        priority: 64,
        link: Some(SFX_PISTOL as usize),
        pitch: 150,
        volume: 0,
    },
    sound("tink", 60),
    sound("bdopn", 100),
    sound("bdcls", 100),
    sound("itmbk", 100),
    sound("flame", 32),
    sound("flamst", 32),
    sound("getpow", 60),
    sound("bospit", 70),
    sound("boscub", 70),
    sound("bossit", 70),
    sound("bospn", 70),
    sound("bosdth", 70),
    sound("manatk", 70),
    sound("mandth", 70),
    sound("sssit", 70),
    sound("ssdth", 70),
    sound("keenpn", 70),
    sound("keendt", 70),
    sound("skeact", 70),
    sound("skesit", 70),
    sound("skeatk", 70),
    sound("radio", 60),
];
