//! What every monster, weapon and object looks like and does (`info.c`): the
//! sprite names, the animation frames ("states") and the kinds of thing. These
//! are the values before the game data's patch; use the copy in `defs::Defs`.
//!
//! The names and the order are the original's. Fields are plain `i32`, like the
//! original's, because a patch can put any number in them.

use crate::{fixed::FRACUNIT, sounds::*};

// Sprite numbers.
pub const SPR_TROO: i32 = 0;
pub const SPR_SHTG: i32 = 1;
pub const SPR_PUNG: i32 = 2;
pub const SPR_PISG: i32 = 3;
pub const SPR_PISF: i32 = 4;
pub const SPR_SHTF: i32 = 5;
pub const SPR_SHT2: i32 = 6;
pub const SPR_CHGG: i32 = 7;
pub const SPR_CHGF: i32 = 8;
pub const SPR_MISG: i32 = 9;
pub const SPR_MISF: i32 = 10;
pub const SPR_SAWG: i32 = 11;
pub const SPR_PLSG: i32 = 12;
pub const SPR_PLSF: i32 = 13;
pub const SPR_BFGG: i32 = 14;
pub const SPR_BFGF: i32 = 15;
pub const SPR_BLUD: i32 = 16;
pub const SPR_PUFF: i32 = 17;
pub const SPR_BAL1: i32 = 18;
pub const SPR_BAL2: i32 = 19;
pub const SPR_PLSS: i32 = 20;
pub const SPR_PLSE: i32 = 21;
pub const SPR_MISL: i32 = 22;
pub const SPR_BFS1: i32 = 23;
pub const SPR_BFE1: i32 = 24;
pub const SPR_BFE2: i32 = 25;
pub const SPR_TFOG: i32 = 26;
pub const SPR_IFOG: i32 = 27;
pub const SPR_PLAY: i32 = 28;
pub const SPR_POSS: i32 = 29;
pub const SPR_SPOS: i32 = 30;
pub const SPR_VILE: i32 = 31;
pub const SPR_FIRE: i32 = 32;
pub const SPR_FATB: i32 = 33;
pub const SPR_FBXP: i32 = 34;
pub const SPR_SKEL: i32 = 35;
pub const SPR_MANF: i32 = 36;
pub const SPR_FATT: i32 = 37;
pub const SPR_CPOS: i32 = 38;
pub const SPR_SARG: i32 = 39;
pub const SPR_HEAD: i32 = 40;
pub const SPR_BAL7: i32 = 41;
pub const SPR_BOSS: i32 = 42;
pub const SPR_BOS2: i32 = 43;
pub const SPR_SKUL: i32 = 44;
pub const SPR_SPID: i32 = 45;
pub const SPR_BSPI: i32 = 46;
pub const SPR_APLS: i32 = 47;
pub const SPR_APBX: i32 = 48;
pub const SPR_CYBR: i32 = 49;
pub const SPR_PAIN: i32 = 50;
pub const SPR_SSWV: i32 = 51;
pub const SPR_KEEN: i32 = 52;
pub const SPR_BBRN: i32 = 53;
pub const SPR_BOSF: i32 = 54;
pub const SPR_ARM1: i32 = 55;
pub const SPR_ARM2: i32 = 56;
pub const SPR_BAR1: i32 = 57;
pub const SPR_BEXP: i32 = 58;
pub const SPR_FCAN: i32 = 59;
pub const SPR_BON1: i32 = 60;
pub const SPR_BON2: i32 = 61;
pub const SPR_BKEY: i32 = 62;
pub const SPR_RKEY: i32 = 63;
pub const SPR_YKEY: i32 = 64;
pub const SPR_BSKU: i32 = 65;
pub const SPR_RSKU: i32 = 66;
pub const SPR_YSKU: i32 = 67;
pub const SPR_STIM: i32 = 68;
pub const SPR_MEDI: i32 = 69;
pub const SPR_SOUL: i32 = 70;
pub const SPR_PINV: i32 = 71;
pub const SPR_PSTR: i32 = 72;
pub const SPR_PINS: i32 = 73;
pub const SPR_MEGA: i32 = 74;
pub const SPR_SUIT: i32 = 75;
pub const SPR_PMAP: i32 = 76;
pub const SPR_PVIS: i32 = 77;
pub const SPR_CLIP: i32 = 78;
pub const SPR_AMMO: i32 = 79;
pub const SPR_ROCK: i32 = 80;
pub const SPR_BROK: i32 = 81;
pub const SPR_CELL: i32 = 82;
pub const SPR_CELP: i32 = 83;
pub const SPR_SHEL: i32 = 84;
pub const SPR_SBOX: i32 = 85;
pub const SPR_BPAK: i32 = 86;
pub const SPR_BFUG: i32 = 87;
pub const SPR_MGUN: i32 = 88;
pub const SPR_CSAW: i32 = 89;
pub const SPR_LAUN: i32 = 90;
pub const SPR_PLAS: i32 = 91;
pub const SPR_SHOT: i32 = 92;
pub const SPR_SGN2: i32 = 93;
pub const SPR_COLU: i32 = 94;
pub const SPR_SMT2: i32 = 95;
pub const SPR_GOR1: i32 = 96;
pub const SPR_POL2: i32 = 97;
pub const SPR_POL5: i32 = 98;
pub const SPR_POL4: i32 = 99;
pub const SPR_POL3: i32 = 100;
pub const SPR_POL1: i32 = 101;
pub const SPR_POL6: i32 = 102;
pub const SPR_GOR2: i32 = 103;
pub const SPR_GOR3: i32 = 104;
pub const SPR_GOR4: i32 = 105;
pub const SPR_GOR5: i32 = 106;
pub const SPR_SMIT: i32 = 107;
pub const SPR_COL1: i32 = 108;
pub const SPR_COL2: i32 = 109;
pub const SPR_COL3: i32 = 110;
pub const SPR_COL4: i32 = 111;
pub const SPR_CAND: i32 = 112;
pub const SPR_CBRA: i32 = 113;
pub const SPR_COL6: i32 = 114;
pub const SPR_TRE1: i32 = 115;
pub const SPR_TRE2: i32 = 116;
pub const SPR_ELEC: i32 = 117;
pub const SPR_CEYE: i32 = 118;
pub const SPR_FSKU: i32 = 119;
pub const SPR_COL5: i32 = 120;
pub const SPR_TBLU: i32 = 121;
pub const SPR_TGRN: i32 = 122;
pub const SPR_TRED: i32 = 123;
pub const SPR_SMBT: i32 = 124;
pub const SPR_SMGT: i32 = 125;
pub const SPR_SMRT: i32 = 126;
pub const SPR_HDB1: i32 = 127;
pub const SPR_HDB2: i32 = 128;
pub const SPR_HDB3: i32 = 129;
pub const SPR_HDB4: i32 = 130;
pub const SPR_HDB5: i32 = 131;
pub const SPR_HDB6: i32 = 132;
pub const SPR_POB1: i32 = 133;
pub const SPR_POB2: i32 = 134;
pub const SPR_BRS1: i32 = 135;
pub const SPR_TLMP: i32 = 136;
pub const SPR_TLP2: i32 = 137;
pub const NUMSPRITES: usize = 138;

/// The first four letters of each sprite's lumps.
#[rustfmt::skip]
pub const SPRNAMES: [&str; NUMSPRITES] = [
    "TROO", "SHTG", "PUNG", "PISG", "PISF", "SHTF", "SHT2", "CHGG", "CHGF", "MISG",
    "MISF", "SAWG", "PLSG", "PLSF", "BFGG", "BFGF", "BLUD", "PUFF", "BAL1", "BAL2",
    "PLSS", "PLSE", "MISL", "BFS1", "BFE1", "BFE2", "TFOG", "IFOG", "PLAY", "POSS",
    "SPOS", "VILE", "FIRE", "FATB", "FBXP", "SKEL", "MANF", "FATT", "CPOS", "SARG",
    "HEAD", "BAL7", "BOSS", "BOS2", "SKUL", "SPID", "BSPI", "APLS", "APBX", "CYBR",
    "PAIN", "SSWV", "KEEN", "BBRN", "BOSF", "ARM1", "ARM2", "BAR1", "BEXP", "FCAN",
    "BON1", "BON2", "BKEY", "RKEY", "YKEY", "BSKU", "RSKU", "YSKU", "STIM", "MEDI",
    "SOUL", "PINV", "PSTR", "PINS", "MEGA", "SUIT", "PMAP", "PVIS", "CLIP", "AMMO",
    "ROCK", "BROK", "CELL", "CELP", "SHEL", "SBOX", "BPAK", "BFUG", "MGUN", "CSAW",
    "LAUN", "PLAS", "SHOT", "SGN2", "COLU", "SMT2", "GOR1", "POL2", "POL5", "POL4",
    "POL3", "POL1", "POL6", "GOR2", "GOR3", "GOR4", "GOR5", "SMIT", "COL1", "COL2",
    "COL3", "COL4", "CAND", "CBRA", "COL6", "TRE1", "TRE2", "ELEC", "CEYE", "FSKU",
    "COL5", "TBLU", "TGRN", "TRED", "SMBT", "SMGT", "SMRT", "HDB1", "HDB2", "HDB3",
    "HDB4", "HDB5", "HDB6", "POB1", "POB2", "BRS1", "TLMP", "TLP2",
];

// State numbers.
pub const S_NULL: i32 = 0;
pub const S_LIGHTDONE: i32 = 1;
pub const S_PUNCH: i32 = 2;
pub const S_PUNCHDOWN: i32 = 3;
pub const S_PUNCHUP: i32 = 4;
pub const S_PUNCH1: i32 = 5;
pub const S_PUNCH2: i32 = 6;
pub const S_PUNCH3: i32 = 7;
pub const S_PUNCH4: i32 = 8;
pub const S_PUNCH5: i32 = 9;
pub const S_PISTOL: i32 = 10;
pub const S_PISTOLDOWN: i32 = 11;
pub const S_PISTOLUP: i32 = 12;
pub const S_PISTOL1: i32 = 13;
pub const S_PISTOL2: i32 = 14;
pub const S_PISTOL3: i32 = 15;
pub const S_PISTOL4: i32 = 16;
pub const S_PISTOLFLASH: i32 = 17;
pub const S_SGUN: i32 = 18;
pub const S_SGUNDOWN: i32 = 19;
pub const S_SGUNUP: i32 = 20;
pub const S_SGUN1: i32 = 21;
pub const S_SGUN2: i32 = 22;
pub const S_SGUN3: i32 = 23;
pub const S_SGUN4: i32 = 24;
pub const S_SGUN5: i32 = 25;
pub const S_SGUN6: i32 = 26;
pub const S_SGUN7: i32 = 27;
pub const S_SGUN8: i32 = 28;
pub const S_SGUN9: i32 = 29;
pub const S_SGUNFLASH1: i32 = 30;
pub const S_SGUNFLASH2: i32 = 31;
pub const S_DSGUN: i32 = 32;
pub const S_DSGUNDOWN: i32 = 33;
pub const S_DSGUNUP: i32 = 34;
pub const S_DSGUN1: i32 = 35;
pub const S_DSGUN2: i32 = 36;
pub const S_DSGUN3: i32 = 37;
pub const S_DSGUN4: i32 = 38;
pub const S_DSGUN5: i32 = 39;
pub const S_DSGUN6: i32 = 40;
pub const S_DSGUN7: i32 = 41;
pub const S_DSGUN8: i32 = 42;
pub const S_DSGUN9: i32 = 43;
pub const S_DSGUN10: i32 = 44;
pub const S_DSNR1: i32 = 45;
pub const S_DSNR2: i32 = 46;
pub const S_DSGUNFLASH1: i32 = 47;
pub const S_DSGUNFLASH2: i32 = 48;
pub const S_CHAIN: i32 = 49;
pub const S_CHAINDOWN: i32 = 50;
pub const S_CHAINUP: i32 = 51;
pub const S_CHAIN1: i32 = 52;
pub const S_CHAIN2: i32 = 53;
pub const S_CHAIN3: i32 = 54;
pub const S_CHAINFLASH1: i32 = 55;
pub const S_CHAINFLASH2: i32 = 56;
pub const S_MISSILE: i32 = 57;
pub const S_MISSILEDOWN: i32 = 58;
pub const S_MISSILEUP: i32 = 59;
pub const S_MISSILE1: i32 = 60;
pub const S_MISSILE2: i32 = 61;
pub const S_MISSILE3: i32 = 62;
pub const S_MISSILEFLASH1: i32 = 63;
pub const S_MISSILEFLASH2: i32 = 64;
pub const S_MISSILEFLASH3: i32 = 65;
pub const S_MISSILEFLASH4: i32 = 66;
pub const S_SAW: i32 = 67;
pub const S_SAWB: i32 = 68;
pub const S_SAWDOWN: i32 = 69;
pub const S_SAWUP: i32 = 70;
pub const S_SAW1: i32 = 71;
pub const S_SAW2: i32 = 72;
pub const S_SAW3: i32 = 73;
pub const S_PLASMA: i32 = 74;
pub const S_PLASMADOWN: i32 = 75;
pub const S_PLASMAUP: i32 = 76;
pub const S_PLASMA1: i32 = 77;
pub const S_PLASMA2: i32 = 78;
pub const S_PLASMAFLASH1: i32 = 79;
pub const S_PLASMAFLASH2: i32 = 80;
pub const S_BFG: i32 = 81;
pub const S_BFGDOWN: i32 = 82;
pub const S_BFGUP: i32 = 83;
pub const S_BFG1: i32 = 84;
pub const S_BFG2: i32 = 85;
pub const S_BFG3: i32 = 86;
pub const S_BFG4: i32 = 87;
pub const S_BFGFLASH1: i32 = 88;
pub const S_BFGFLASH2: i32 = 89;
pub const S_BLOOD1: i32 = 90;
pub const S_BLOOD2: i32 = 91;
pub const S_BLOOD3: i32 = 92;
pub const S_PUFF1: i32 = 93;
pub const S_PUFF2: i32 = 94;
pub const S_PUFF3: i32 = 95;
pub const S_PUFF4: i32 = 96;
pub const S_TBALL1: i32 = 97;
pub const S_TBALL2: i32 = 98;
pub const S_TBALLX1: i32 = 99;
pub const S_TBALLX2: i32 = 100;
pub const S_TBALLX3: i32 = 101;
pub const S_RBALL1: i32 = 102;
pub const S_RBALL2: i32 = 103;
pub const S_RBALLX1: i32 = 104;
pub const S_RBALLX2: i32 = 105;
pub const S_RBALLX3: i32 = 106;
pub const S_PLASBALL: i32 = 107;
pub const S_PLASBALL2: i32 = 108;
pub const S_PLASEXP: i32 = 109;
pub const S_PLASEXP2: i32 = 110;
pub const S_PLASEXP3: i32 = 111;
pub const S_PLASEXP4: i32 = 112;
pub const S_PLASEXP5: i32 = 113;
pub const S_ROCKET: i32 = 114;
pub const S_BFGSHOT: i32 = 115;
pub const S_BFGSHOT2: i32 = 116;
pub const S_BFGLAND: i32 = 117;
pub const S_BFGLAND2: i32 = 118;
pub const S_BFGLAND3: i32 = 119;
pub const S_BFGLAND4: i32 = 120;
pub const S_BFGLAND5: i32 = 121;
pub const S_BFGLAND6: i32 = 122;
pub const S_BFGEXP: i32 = 123;
pub const S_BFGEXP2: i32 = 124;
pub const S_BFGEXP3: i32 = 125;
pub const S_BFGEXP4: i32 = 126;
pub const S_EXPLODE1: i32 = 127;
pub const S_EXPLODE2: i32 = 128;
pub const S_EXPLODE3: i32 = 129;
pub const S_TFOG: i32 = 130;
pub const S_TFOG01: i32 = 131;
pub const S_TFOG02: i32 = 132;
pub const S_TFOG2: i32 = 133;
pub const S_TFOG3: i32 = 134;
pub const S_TFOG4: i32 = 135;
pub const S_TFOG5: i32 = 136;
pub const S_TFOG6: i32 = 137;
pub const S_TFOG7: i32 = 138;
pub const S_TFOG8: i32 = 139;
pub const S_TFOG9: i32 = 140;
pub const S_TFOG10: i32 = 141;
pub const S_IFOG: i32 = 142;
pub const S_IFOG01: i32 = 143;
pub const S_IFOG02: i32 = 144;
pub const S_IFOG2: i32 = 145;
pub const S_IFOG3: i32 = 146;
pub const S_IFOG4: i32 = 147;
pub const S_IFOG5: i32 = 148;
pub const S_PLAY: i32 = 149;
pub const S_PLAY_RUN1: i32 = 150;
pub const S_PLAY_RUN2: i32 = 151;
pub const S_PLAY_RUN3: i32 = 152;
pub const S_PLAY_RUN4: i32 = 153;
pub const S_PLAY_ATK1: i32 = 154;
pub const S_PLAY_ATK2: i32 = 155;
pub const S_PLAY_PAIN: i32 = 156;
pub const S_PLAY_PAIN2: i32 = 157;
pub const S_PLAY_DIE1: i32 = 158;
pub const S_PLAY_DIE2: i32 = 159;
pub const S_PLAY_DIE3: i32 = 160;
pub const S_PLAY_DIE4: i32 = 161;
pub const S_PLAY_DIE5: i32 = 162;
pub const S_PLAY_DIE6: i32 = 163;
pub const S_PLAY_DIE7: i32 = 164;
pub const S_PLAY_XDIE1: i32 = 165;
pub const S_PLAY_XDIE2: i32 = 166;
pub const S_PLAY_XDIE3: i32 = 167;
pub const S_PLAY_XDIE4: i32 = 168;
pub const S_PLAY_XDIE5: i32 = 169;
pub const S_PLAY_XDIE6: i32 = 170;
pub const S_PLAY_XDIE7: i32 = 171;
pub const S_PLAY_XDIE8: i32 = 172;
pub const S_PLAY_XDIE9: i32 = 173;
pub const S_POSS_STND: i32 = 174;
pub const S_POSS_STND2: i32 = 175;
pub const S_POSS_RUN1: i32 = 176;
pub const S_POSS_RUN2: i32 = 177;
pub const S_POSS_RUN3: i32 = 178;
pub const S_POSS_RUN4: i32 = 179;
pub const S_POSS_RUN5: i32 = 180;
pub const S_POSS_RUN6: i32 = 181;
pub const S_POSS_RUN7: i32 = 182;
pub const S_POSS_RUN8: i32 = 183;
pub const S_POSS_ATK1: i32 = 184;
pub const S_POSS_ATK2: i32 = 185;
pub const S_POSS_ATK3: i32 = 186;
pub const S_POSS_PAIN: i32 = 187;
pub const S_POSS_PAIN2: i32 = 188;
pub const S_POSS_DIE1: i32 = 189;
pub const S_POSS_DIE2: i32 = 190;
pub const S_POSS_DIE3: i32 = 191;
pub const S_POSS_DIE4: i32 = 192;
pub const S_POSS_DIE5: i32 = 193;
pub const S_POSS_XDIE1: i32 = 194;
pub const S_POSS_XDIE2: i32 = 195;
pub const S_POSS_XDIE3: i32 = 196;
pub const S_POSS_XDIE4: i32 = 197;
pub const S_POSS_XDIE5: i32 = 198;
pub const S_POSS_XDIE6: i32 = 199;
pub const S_POSS_XDIE7: i32 = 200;
pub const S_POSS_XDIE8: i32 = 201;
pub const S_POSS_XDIE9: i32 = 202;
pub const S_POSS_RAISE1: i32 = 203;
pub const S_POSS_RAISE2: i32 = 204;
pub const S_POSS_RAISE3: i32 = 205;
pub const S_POSS_RAISE4: i32 = 206;
pub const S_SPOS_STND: i32 = 207;
pub const S_SPOS_STND2: i32 = 208;
pub const S_SPOS_RUN1: i32 = 209;
pub const S_SPOS_RUN2: i32 = 210;
pub const S_SPOS_RUN3: i32 = 211;
pub const S_SPOS_RUN4: i32 = 212;
pub const S_SPOS_RUN5: i32 = 213;
pub const S_SPOS_RUN6: i32 = 214;
pub const S_SPOS_RUN7: i32 = 215;
pub const S_SPOS_RUN8: i32 = 216;
pub const S_SPOS_ATK1: i32 = 217;
pub const S_SPOS_ATK2: i32 = 218;
pub const S_SPOS_ATK3: i32 = 219;
pub const S_SPOS_PAIN: i32 = 220;
pub const S_SPOS_PAIN2: i32 = 221;
pub const S_SPOS_DIE1: i32 = 222;
pub const S_SPOS_DIE2: i32 = 223;
pub const S_SPOS_DIE3: i32 = 224;
pub const S_SPOS_DIE4: i32 = 225;
pub const S_SPOS_DIE5: i32 = 226;
pub const S_SPOS_XDIE1: i32 = 227;
pub const S_SPOS_XDIE2: i32 = 228;
pub const S_SPOS_XDIE3: i32 = 229;
pub const S_SPOS_XDIE4: i32 = 230;
pub const S_SPOS_XDIE5: i32 = 231;
pub const S_SPOS_XDIE6: i32 = 232;
pub const S_SPOS_XDIE7: i32 = 233;
pub const S_SPOS_XDIE8: i32 = 234;
pub const S_SPOS_XDIE9: i32 = 235;
pub const S_SPOS_RAISE1: i32 = 236;
pub const S_SPOS_RAISE2: i32 = 237;
pub const S_SPOS_RAISE3: i32 = 238;
pub const S_SPOS_RAISE4: i32 = 239;
pub const S_SPOS_RAISE5: i32 = 240;
pub const S_VILE_STND: i32 = 241;
pub const S_VILE_STND2: i32 = 242;
pub const S_VILE_RUN1: i32 = 243;
pub const S_VILE_RUN2: i32 = 244;
pub const S_VILE_RUN3: i32 = 245;
pub const S_VILE_RUN4: i32 = 246;
pub const S_VILE_RUN5: i32 = 247;
pub const S_VILE_RUN6: i32 = 248;
pub const S_VILE_RUN7: i32 = 249;
pub const S_VILE_RUN8: i32 = 250;
pub const S_VILE_RUN9: i32 = 251;
pub const S_VILE_RUN10: i32 = 252;
pub const S_VILE_RUN11: i32 = 253;
pub const S_VILE_RUN12: i32 = 254;
pub const S_VILE_ATK1: i32 = 255;
pub const S_VILE_ATK2: i32 = 256;
pub const S_VILE_ATK3: i32 = 257;
pub const S_VILE_ATK4: i32 = 258;
pub const S_VILE_ATK5: i32 = 259;
pub const S_VILE_ATK6: i32 = 260;
pub const S_VILE_ATK7: i32 = 261;
pub const S_VILE_ATK8: i32 = 262;
pub const S_VILE_ATK9: i32 = 263;
pub const S_VILE_ATK10: i32 = 264;
pub const S_VILE_ATK11: i32 = 265;
pub const S_VILE_HEAL1: i32 = 266;
pub const S_VILE_HEAL2: i32 = 267;
pub const S_VILE_HEAL3: i32 = 268;
pub const S_VILE_PAIN: i32 = 269;
pub const S_VILE_PAIN2: i32 = 270;
pub const S_VILE_DIE1: i32 = 271;
pub const S_VILE_DIE2: i32 = 272;
pub const S_VILE_DIE3: i32 = 273;
pub const S_VILE_DIE4: i32 = 274;
pub const S_VILE_DIE5: i32 = 275;
pub const S_VILE_DIE6: i32 = 276;
pub const S_VILE_DIE7: i32 = 277;
pub const S_VILE_DIE8: i32 = 278;
pub const S_VILE_DIE9: i32 = 279;
pub const S_VILE_DIE10: i32 = 280;
pub const S_FIRE1: i32 = 281;
pub const S_FIRE2: i32 = 282;
pub const S_FIRE3: i32 = 283;
pub const S_FIRE4: i32 = 284;
pub const S_FIRE5: i32 = 285;
pub const S_FIRE6: i32 = 286;
pub const S_FIRE7: i32 = 287;
pub const S_FIRE8: i32 = 288;
pub const S_FIRE9: i32 = 289;
pub const S_FIRE10: i32 = 290;
pub const S_FIRE11: i32 = 291;
pub const S_FIRE12: i32 = 292;
pub const S_FIRE13: i32 = 293;
pub const S_FIRE14: i32 = 294;
pub const S_FIRE15: i32 = 295;
pub const S_FIRE16: i32 = 296;
pub const S_FIRE17: i32 = 297;
pub const S_FIRE18: i32 = 298;
pub const S_FIRE19: i32 = 299;
pub const S_FIRE20: i32 = 300;
pub const S_FIRE21: i32 = 301;
pub const S_FIRE22: i32 = 302;
pub const S_FIRE23: i32 = 303;
pub const S_FIRE24: i32 = 304;
pub const S_FIRE25: i32 = 305;
pub const S_FIRE26: i32 = 306;
pub const S_FIRE27: i32 = 307;
pub const S_FIRE28: i32 = 308;
pub const S_FIRE29: i32 = 309;
pub const S_FIRE30: i32 = 310;
pub const S_SMOKE1: i32 = 311;
pub const S_SMOKE2: i32 = 312;
pub const S_SMOKE3: i32 = 313;
pub const S_SMOKE4: i32 = 314;
pub const S_SMOKE5: i32 = 315;
pub const S_TRACER: i32 = 316;
pub const S_TRACER2: i32 = 317;
pub const S_TRACEEXP1: i32 = 318;
pub const S_TRACEEXP2: i32 = 319;
pub const S_TRACEEXP3: i32 = 320;
pub const S_SKEL_STND: i32 = 321;
pub const S_SKEL_STND2: i32 = 322;
pub const S_SKEL_RUN1: i32 = 323;
pub const S_SKEL_RUN2: i32 = 324;
pub const S_SKEL_RUN3: i32 = 325;
pub const S_SKEL_RUN4: i32 = 326;
pub const S_SKEL_RUN5: i32 = 327;
pub const S_SKEL_RUN6: i32 = 328;
pub const S_SKEL_RUN7: i32 = 329;
pub const S_SKEL_RUN8: i32 = 330;
pub const S_SKEL_RUN9: i32 = 331;
pub const S_SKEL_RUN10: i32 = 332;
pub const S_SKEL_RUN11: i32 = 333;
pub const S_SKEL_RUN12: i32 = 334;
pub const S_SKEL_FIST1: i32 = 335;
pub const S_SKEL_FIST2: i32 = 336;
pub const S_SKEL_FIST3: i32 = 337;
pub const S_SKEL_FIST4: i32 = 338;
pub const S_SKEL_MISS1: i32 = 339;
pub const S_SKEL_MISS2: i32 = 340;
pub const S_SKEL_MISS3: i32 = 341;
pub const S_SKEL_MISS4: i32 = 342;
pub const S_SKEL_PAIN: i32 = 343;
pub const S_SKEL_PAIN2: i32 = 344;
pub const S_SKEL_DIE1: i32 = 345;
pub const S_SKEL_DIE2: i32 = 346;
pub const S_SKEL_DIE3: i32 = 347;
pub const S_SKEL_DIE4: i32 = 348;
pub const S_SKEL_DIE5: i32 = 349;
pub const S_SKEL_DIE6: i32 = 350;
pub const S_SKEL_RAISE1: i32 = 351;
pub const S_SKEL_RAISE2: i32 = 352;
pub const S_SKEL_RAISE3: i32 = 353;
pub const S_SKEL_RAISE4: i32 = 354;
pub const S_SKEL_RAISE5: i32 = 355;
pub const S_SKEL_RAISE6: i32 = 356;
pub const S_FATSHOT1: i32 = 357;
pub const S_FATSHOT2: i32 = 358;
pub const S_FATSHOTX1: i32 = 359;
pub const S_FATSHOTX2: i32 = 360;
pub const S_FATSHOTX3: i32 = 361;
pub const S_FATT_STND: i32 = 362;
pub const S_FATT_STND2: i32 = 363;
pub const S_FATT_RUN1: i32 = 364;
pub const S_FATT_RUN2: i32 = 365;
pub const S_FATT_RUN3: i32 = 366;
pub const S_FATT_RUN4: i32 = 367;
pub const S_FATT_RUN5: i32 = 368;
pub const S_FATT_RUN6: i32 = 369;
pub const S_FATT_RUN7: i32 = 370;
pub const S_FATT_RUN8: i32 = 371;
pub const S_FATT_RUN9: i32 = 372;
pub const S_FATT_RUN10: i32 = 373;
pub const S_FATT_RUN11: i32 = 374;
pub const S_FATT_RUN12: i32 = 375;
pub const S_FATT_ATK1: i32 = 376;
pub const S_FATT_ATK2: i32 = 377;
pub const S_FATT_ATK3: i32 = 378;
pub const S_FATT_ATK4: i32 = 379;
pub const S_FATT_ATK5: i32 = 380;
pub const S_FATT_ATK6: i32 = 381;
pub const S_FATT_ATK7: i32 = 382;
pub const S_FATT_ATK8: i32 = 383;
pub const S_FATT_ATK9: i32 = 384;
pub const S_FATT_ATK10: i32 = 385;
pub const S_FATT_PAIN: i32 = 386;
pub const S_FATT_PAIN2: i32 = 387;
pub const S_FATT_DIE1: i32 = 388;
pub const S_FATT_DIE2: i32 = 389;
pub const S_FATT_DIE3: i32 = 390;
pub const S_FATT_DIE4: i32 = 391;
pub const S_FATT_DIE5: i32 = 392;
pub const S_FATT_DIE6: i32 = 393;
pub const S_FATT_DIE7: i32 = 394;
pub const S_FATT_DIE8: i32 = 395;
pub const S_FATT_DIE9: i32 = 396;
pub const S_FATT_DIE10: i32 = 397;
pub const S_FATT_RAISE1: i32 = 398;
pub const S_FATT_RAISE2: i32 = 399;
pub const S_FATT_RAISE3: i32 = 400;
pub const S_FATT_RAISE4: i32 = 401;
pub const S_FATT_RAISE5: i32 = 402;
pub const S_FATT_RAISE6: i32 = 403;
pub const S_FATT_RAISE7: i32 = 404;
pub const S_FATT_RAISE8: i32 = 405;
pub const S_CPOS_STND: i32 = 406;
pub const S_CPOS_STND2: i32 = 407;
pub const S_CPOS_RUN1: i32 = 408;
pub const S_CPOS_RUN2: i32 = 409;
pub const S_CPOS_RUN3: i32 = 410;
pub const S_CPOS_RUN4: i32 = 411;
pub const S_CPOS_RUN5: i32 = 412;
pub const S_CPOS_RUN6: i32 = 413;
pub const S_CPOS_RUN7: i32 = 414;
pub const S_CPOS_RUN8: i32 = 415;
pub const S_CPOS_ATK1: i32 = 416;
pub const S_CPOS_ATK2: i32 = 417;
pub const S_CPOS_ATK3: i32 = 418;
pub const S_CPOS_ATK4: i32 = 419;
pub const S_CPOS_PAIN: i32 = 420;
pub const S_CPOS_PAIN2: i32 = 421;
pub const S_CPOS_DIE1: i32 = 422;
pub const S_CPOS_DIE2: i32 = 423;
pub const S_CPOS_DIE3: i32 = 424;
pub const S_CPOS_DIE4: i32 = 425;
pub const S_CPOS_DIE5: i32 = 426;
pub const S_CPOS_DIE6: i32 = 427;
pub const S_CPOS_DIE7: i32 = 428;
pub const S_CPOS_XDIE1: i32 = 429;
pub const S_CPOS_XDIE2: i32 = 430;
pub const S_CPOS_XDIE3: i32 = 431;
pub const S_CPOS_XDIE4: i32 = 432;
pub const S_CPOS_XDIE5: i32 = 433;
pub const S_CPOS_XDIE6: i32 = 434;
pub const S_CPOS_RAISE1: i32 = 435;
pub const S_CPOS_RAISE2: i32 = 436;
pub const S_CPOS_RAISE3: i32 = 437;
pub const S_CPOS_RAISE4: i32 = 438;
pub const S_CPOS_RAISE5: i32 = 439;
pub const S_CPOS_RAISE6: i32 = 440;
pub const S_CPOS_RAISE7: i32 = 441;
pub const S_TROO_STND: i32 = 442;
pub const S_TROO_STND2: i32 = 443;
pub const S_TROO_RUN1: i32 = 444;
pub const S_TROO_RUN2: i32 = 445;
pub const S_TROO_RUN3: i32 = 446;
pub const S_TROO_RUN4: i32 = 447;
pub const S_TROO_RUN5: i32 = 448;
pub const S_TROO_RUN6: i32 = 449;
pub const S_TROO_RUN7: i32 = 450;
pub const S_TROO_RUN8: i32 = 451;
pub const S_TROO_ATK1: i32 = 452;
pub const S_TROO_ATK2: i32 = 453;
pub const S_TROO_ATK3: i32 = 454;
pub const S_TROO_PAIN: i32 = 455;
pub const S_TROO_PAIN2: i32 = 456;
pub const S_TROO_DIE1: i32 = 457;
pub const S_TROO_DIE2: i32 = 458;
pub const S_TROO_DIE3: i32 = 459;
pub const S_TROO_DIE4: i32 = 460;
pub const S_TROO_DIE5: i32 = 461;
pub const S_TROO_XDIE1: i32 = 462;
pub const S_TROO_XDIE2: i32 = 463;
pub const S_TROO_XDIE3: i32 = 464;
pub const S_TROO_XDIE4: i32 = 465;
pub const S_TROO_XDIE5: i32 = 466;
pub const S_TROO_XDIE6: i32 = 467;
pub const S_TROO_XDIE7: i32 = 468;
pub const S_TROO_XDIE8: i32 = 469;
pub const S_TROO_RAISE1: i32 = 470;
pub const S_TROO_RAISE2: i32 = 471;
pub const S_TROO_RAISE3: i32 = 472;
pub const S_TROO_RAISE4: i32 = 473;
pub const S_TROO_RAISE5: i32 = 474;
pub const S_SARG_STND: i32 = 475;
pub const S_SARG_STND2: i32 = 476;
pub const S_SARG_RUN1: i32 = 477;
pub const S_SARG_RUN2: i32 = 478;
pub const S_SARG_RUN3: i32 = 479;
pub const S_SARG_RUN4: i32 = 480;
pub const S_SARG_RUN5: i32 = 481;
pub const S_SARG_RUN6: i32 = 482;
pub const S_SARG_RUN7: i32 = 483;
pub const S_SARG_RUN8: i32 = 484;
pub const S_SARG_ATK1: i32 = 485;
pub const S_SARG_ATK2: i32 = 486;
pub const S_SARG_ATK3: i32 = 487;
pub const S_SARG_PAIN: i32 = 488;
pub const S_SARG_PAIN2: i32 = 489;
pub const S_SARG_DIE1: i32 = 490;
pub const S_SARG_DIE2: i32 = 491;
pub const S_SARG_DIE3: i32 = 492;
pub const S_SARG_DIE4: i32 = 493;
pub const S_SARG_DIE5: i32 = 494;
pub const S_SARG_DIE6: i32 = 495;
pub const S_SARG_RAISE1: i32 = 496;
pub const S_SARG_RAISE2: i32 = 497;
pub const S_SARG_RAISE3: i32 = 498;
pub const S_SARG_RAISE4: i32 = 499;
pub const S_SARG_RAISE5: i32 = 500;
pub const S_SARG_RAISE6: i32 = 501;
pub const S_HEAD_STND: i32 = 502;
pub const S_HEAD_RUN1: i32 = 503;
pub const S_HEAD_ATK1: i32 = 504;
pub const S_HEAD_ATK2: i32 = 505;
pub const S_HEAD_ATK3: i32 = 506;
pub const S_HEAD_PAIN: i32 = 507;
pub const S_HEAD_PAIN2: i32 = 508;
pub const S_HEAD_PAIN3: i32 = 509;
pub const S_HEAD_DIE1: i32 = 510;
pub const S_HEAD_DIE2: i32 = 511;
pub const S_HEAD_DIE3: i32 = 512;
pub const S_HEAD_DIE4: i32 = 513;
pub const S_HEAD_DIE5: i32 = 514;
pub const S_HEAD_DIE6: i32 = 515;
pub const S_HEAD_RAISE1: i32 = 516;
pub const S_HEAD_RAISE2: i32 = 517;
pub const S_HEAD_RAISE3: i32 = 518;
pub const S_HEAD_RAISE4: i32 = 519;
pub const S_HEAD_RAISE5: i32 = 520;
pub const S_HEAD_RAISE6: i32 = 521;
pub const S_BRBALL1: i32 = 522;
pub const S_BRBALL2: i32 = 523;
pub const S_BRBALLX1: i32 = 524;
pub const S_BRBALLX2: i32 = 525;
pub const S_BRBALLX3: i32 = 526;
pub const S_BOSS_STND: i32 = 527;
pub const S_BOSS_STND2: i32 = 528;
pub const S_BOSS_RUN1: i32 = 529;
pub const S_BOSS_RUN2: i32 = 530;
pub const S_BOSS_RUN3: i32 = 531;
pub const S_BOSS_RUN4: i32 = 532;
pub const S_BOSS_RUN5: i32 = 533;
pub const S_BOSS_RUN6: i32 = 534;
pub const S_BOSS_RUN7: i32 = 535;
pub const S_BOSS_RUN8: i32 = 536;
pub const S_BOSS_ATK1: i32 = 537;
pub const S_BOSS_ATK2: i32 = 538;
pub const S_BOSS_ATK3: i32 = 539;
pub const S_BOSS_PAIN: i32 = 540;
pub const S_BOSS_PAIN2: i32 = 541;
pub const S_BOSS_DIE1: i32 = 542;
pub const S_BOSS_DIE2: i32 = 543;
pub const S_BOSS_DIE3: i32 = 544;
pub const S_BOSS_DIE4: i32 = 545;
pub const S_BOSS_DIE5: i32 = 546;
pub const S_BOSS_DIE6: i32 = 547;
pub const S_BOSS_DIE7: i32 = 548;
pub const S_BOSS_RAISE1: i32 = 549;
pub const S_BOSS_RAISE2: i32 = 550;
pub const S_BOSS_RAISE3: i32 = 551;
pub const S_BOSS_RAISE4: i32 = 552;
pub const S_BOSS_RAISE5: i32 = 553;
pub const S_BOSS_RAISE6: i32 = 554;
pub const S_BOSS_RAISE7: i32 = 555;
pub const S_BOS2_STND: i32 = 556;
pub const S_BOS2_STND2: i32 = 557;
pub const S_BOS2_RUN1: i32 = 558;
pub const S_BOS2_RUN2: i32 = 559;
pub const S_BOS2_RUN3: i32 = 560;
pub const S_BOS2_RUN4: i32 = 561;
pub const S_BOS2_RUN5: i32 = 562;
pub const S_BOS2_RUN6: i32 = 563;
pub const S_BOS2_RUN7: i32 = 564;
pub const S_BOS2_RUN8: i32 = 565;
pub const S_BOS2_ATK1: i32 = 566;
pub const S_BOS2_ATK2: i32 = 567;
pub const S_BOS2_ATK3: i32 = 568;
pub const S_BOS2_PAIN: i32 = 569;
pub const S_BOS2_PAIN2: i32 = 570;
pub const S_BOS2_DIE1: i32 = 571;
pub const S_BOS2_DIE2: i32 = 572;
pub const S_BOS2_DIE3: i32 = 573;
pub const S_BOS2_DIE4: i32 = 574;
pub const S_BOS2_DIE5: i32 = 575;
pub const S_BOS2_DIE6: i32 = 576;
pub const S_BOS2_DIE7: i32 = 577;
pub const S_BOS2_RAISE1: i32 = 578;
pub const S_BOS2_RAISE2: i32 = 579;
pub const S_BOS2_RAISE3: i32 = 580;
pub const S_BOS2_RAISE4: i32 = 581;
pub const S_BOS2_RAISE5: i32 = 582;
pub const S_BOS2_RAISE6: i32 = 583;
pub const S_BOS2_RAISE7: i32 = 584;
pub const S_SKULL_STND: i32 = 585;
pub const S_SKULL_STND2: i32 = 586;
pub const S_SKULL_RUN1: i32 = 587;
pub const S_SKULL_RUN2: i32 = 588;
pub const S_SKULL_ATK1: i32 = 589;
pub const S_SKULL_ATK2: i32 = 590;
pub const S_SKULL_ATK3: i32 = 591;
pub const S_SKULL_ATK4: i32 = 592;
pub const S_SKULL_PAIN: i32 = 593;
pub const S_SKULL_PAIN2: i32 = 594;
pub const S_SKULL_DIE1: i32 = 595;
pub const S_SKULL_DIE2: i32 = 596;
pub const S_SKULL_DIE3: i32 = 597;
pub const S_SKULL_DIE4: i32 = 598;
pub const S_SKULL_DIE5: i32 = 599;
pub const S_SKULL_DIE6: i32 = 600;
pub const S_SPID_STND: i32 = 601;
pub const S_SPID_STND2: i32 = 602;
pub const S_SPID_RUN1: i32 = 603;
pub const S_SPID_RUN2: i32 = 604;
pub const S_SPID_RUN3: i32 = 605;
pub const S_SPID_RUN4: i32 = 606;
pub const S_SPID_RUN5: i32 = 607;
pub const S_SPID_RUN6: i32 = 608;
pub const S_SPID_RUN7: i32 = 609;
pub const S_SPID_RUN8: i32 = 610;
pub const S_SPID_RUN9: i32 = 611;
pub const S_SPID_RUN10: i32 = 612;
pub const S_SPID_RUN11: i32 = 613;
pub const S_SPID_RUN12: i32 = 614;
pub const S_SPID_ATK1: i32 = 615;
pub const S_SPID_ATK2: i32 = 616;
pub const S_SPID_ATK3: i32 = 617;
pub const S_SPID_ATK4: i32 = 618;
pub const S_SPID_PAIN: i32 = 619;
pub const S_SPID_PAIN2: i32 = 620;
pub const S_SPID_DIE1: i32 = 621;
pub const S_SPID_DIE2: i32 = 622;
pub const S_SPID_DIE3: i32 = 623;
pub const S_SPID_DIE4: i32 = 624;
pub const S_SPID_DIE5: i32 = 625;
pub const S_SPID_DIE6: i32 = 626;
pub const S_SPID_DIE7: i32 = 627;
pub const S_SPID_DIE8: i32 = 628;
pub const S_SPID_DIE9: i32 = 629;
pub const S_SPID_DIE10: i32 = 630;
pub const S_SPID_DIE11: i32 = 631;
pub const S_BSPI_STND: i32 = 632;
pub const S_BSPI_STND2: i32 = 633;
pub const S_BSPI_SIGHT: i32 = 634;
pub const S_BSPI_RUN1: i32 = 635;
pub const S_BSPI_RUN2: i32 = 636;
pub const S_BSPI_RUN3: i32 = 637;
pub const S_BSPI_RUN4: i32 = 638;
pub const S_BSPI_RUN5: i32 = 639;
pub const S_BSPI_RUN6: i32 = 640;
pub const S_BSPI_RUN7: i32 = 641;
pub const S_BSPI_RUN8: i32 = 642;
pub const S_BSPI_RUN9: i32 = 643;
pub const S_BSPI_RUN10: i32 = 644;
pub const S_BSPI_RUN11: i32 = 645;
pub const S_BSPI_RUN12: i32 = 646;
pub const S_BSPI_ATK1: i32 = 647;
pub const S_BSPI_ATK2: i32 = 648;
pub const S_BSPI_ATK3: i32 = 649;
pub const S_BSPI_ATK4: i32 = 650;
pub const S_BSPI_PAIN: i32 = 651;
pub const S_BSPI_PAIN2: i32 = 652;
pub const S_BSPI_DIE1: i32 = 653;
pub const S_BSPI_DIE2: i32 = 654;
pub const S_BSPI_DIE3: i32 = 655;
pub const S_BSPI_DIE4: i32 = 656;
pub const S_BSPI_DIE5: i32 = 657;
pub const S_BSPI_DIE6: i32 = 658;
pub const S_BSPI_DIE7: i32 = 659;
pub const S_BSPI_RAISE1: i32 = 660;
pub const S_BSPI_RAISE2: i32 = 661;
pub const S_BSPI_RAISE3: i32 = 662;
pub const S_BSPI_RAISE4: i32 = 663;
pub const S_BSPI_RAISE5: i32 = 664;
pub const S_BSPI_RAISE6: i32 = 665;
pub const S_BSPI_RAISE7: i32 = 666;
pub const S_ARACH_PLAZ: i32 = 667;
pub const S_ARACH_PLAZ2: i32 = 668;
pub const S_ARACH_PLEX: i32 = 669;
pub const S_ARACH_PLEX2: i32 = 670;
pub const S_ARACH_PLEX3: i32 = 671;
pub const S_ARACH_PLEX4: i32 = 672;
pub const S_ARACH_PLEX5: i32 = 673;
pub const S_CYBER_STND: i32 = 674;
pub const S_CYBER_STND2: i32 = 675;
pub const S_CYBER_RUN1: i32 = 676;
pub const S_CYBER_RUN2: i32 = 677;
pub const S_CYBER_RUN3: i32 = 678;
pub const S_CYBER_RUN4: i32 = 679;
pub const S_CYBER_RUN5: i32 = 680;
pub const S_CYBER_RUN6: i32 = 681;
pub const S_CYBER_RUN7: i32 = 682;
pub const S_CYBER_RUN8: i32 = 683;
pub const S_CYBER_ATK1: i32 = 684;
pub const S_CYBER_ATK2: i32 = 685;
pub const S_CYBER_ATK3: i32 = 686;
pub const S_CYBER_ATK4: i32 = 687;
pub const S_CYBER_ATK5: i32 = 688;
pub const S_CYBER_ATK6: i32 = 689;
pub const S_CYBER_PAIN: i32 = 690;
pub const S_CYBER_DIE1: i32 = 691;
pub const S_CYBER_DIE2: i32 = 692;
pub const S_CYBER_DIE3: i32 = 693;
pub const S_CYBER_DIE4: i32 = 694;
pub const S_CYBER_DIE5: i32 = 695;
pub const S_CYBER_DIE6: i32 = 696;
pub const S_CYBER_DIE7: i32 = 697;
pub const S_CYBER_DIE8: i32 = 698;
pub const S_CYBER_DIE9: i32 = 699;
pub const S_CYBER_DIE10: i32 = 700;
pub const S_PAIN_STND: i32 = 701;
pub const S_PAIN_RUN1: i32 = 702;
pub const S_PAIN_RUN2: i32 = 703;
pub const S_PAIN_RUN3: i32 = 704;
pub const S_PAIN_RUN4: i32 = 705;
pub const S_PAIN_RUN5: i32 = 706;
pub const S_PAIN_RUN6: i32 = 707;
pub const S_PAIN_ATK1: i32 = 708;
pub const S_PAIN_ATK2: i32 = 709;
pub const S_PAIN_ATK3: i32 = 710;
pub const S_PAIN_ATK4: i32 = 711;
pub const S_PAIN_PAIN: i32 = 712;
pub const S_PAIN_PAIN2: i32 = 713;
pub const S_PAIN_DIE1: i32 = 714;
pub const S_PAIN_DIE2: i32 = 715;
pub const S_PAIN_DIE3: i32 = 716;
pub const S_PAIN_DIE4: i32 = 717;
pub const S_PAIN_DIE5: i32 = 718;
pub const S_PAIN_DIE6: i32 = 719;
pub const S_PAIN_RAISE1: i32 = 720;
pub const S_PAIN_RAISE2: i32 = 721;
pub const S_PAIN_RAISE3: i32 = 722;
pub const S_PAIN_RAISE4: i32 = 723;
pub const S_PAIN_RAISE5: i32 = 724;
pub const S_PAIN_RAISE6: i32 = 725;
pub const S_SSWV_STND: i32 = 726;
pub const S_SSWV_STND2: i32 = 727;
pub const S_SSWV_RUN1: i32 = 728;
pub const S_SSWV_RUN2: i32 = 729;
pub const S_SSWV_RUN3: i32 = 730;
pub const S_SSWV_RUN4: i32 = 731;
pub const S_SSWV_RUN5: i32 = 732;
pub const S_SSWV_RUN6: i32 = 733;
pub const S_SSWV_RUN7: i32 = 734;
pub const S_SSWV_RUN8: i32 = 735;
pub const S_SSWV_ATK1: i32 = 736;
pub const S_SSWV_ATK2: i32 = 737;
pub const S_SSWV_ATK3: i32 = 738;
pub const S_SSWV_ATK4: i32 = 739;
pub const S_SSWV_ATK5: i32 = 740;
pub const S_SSWV_ATK6: i32 = 741;
pub const S_SSWV_PAIN: i32 = 742;
pub const S_SSWV_PAIN2: i32 = 743;
pub const S_SSWV_DIE1: i32 = 744;
pub const S_SSWV_DIE2: i32 = 745;
pub const S_SSWV_DIE3: i32 = 746;
pub const S_SSWV_DIE4: i32 = 747;
pub const S_SSWV_DIE5: i32 = 748;
pub const S_SSWV_XDIE1: i32 = 749;
pub const S_SSWV_XDIE2: i32 = 750;
pub const S_SSWV_XDIE3: i32 = 751;
pub const S_SSWV_XDIE4: i32 = 752;
pub const S_SSWV_XDIE5: i32 = 753;
pub const S_SSWV_XDIE6: i32 = 754;
pub const S_SSWV_XDIE7: i32 = 755;
pub const S_SSWV_XDIE8: i32 = 756;
pub const S_SSWV_XDIE9: i32 = 757;
pub const S_SSWV_RAISE1: i32 = 758;
pub const S_SSWV_RAISE2: i32 = 759;
pub const S_SSWV_RAISE3: i32 = 760;
pub const S_SSWV_RAISE4: i32 = 761;
pub const S_SSWV_RAISE5: i32 = 762;
pub const S_KEENSTND: i32 = 763;
pub const S_COMMKEEN: i32 = 764;
pub const S_COMMKEEN2: i32 = 765;
pub const S_COMMKEEN3: i32 = 766;
pub const S_COMMKEEN4: i32 = 767;
pub const S_COMMKEEN5: i32 = 768;
pub const S_COMMKEEN6: i32 = 769;
pub const S_COMMKEEN7: i32 = 770;
pub const S_COMMKEEN8: i32 = 771;
pub const S_COMMKEEN9: i32 = 772;
pub const S_COMMKEEN10: i32 = 773;
pub const S_COMMKEEN11: i32 = 774;
pub const S_COMMKEEN12: i32 = 775;
pub const S_KEENPAIN: i32 = 776;
pub const S_KEENPAIN2: i32 = 777;
pub const S_BRAIN: i32 = 778;
pub const S_BRAIN_PAIN: i32 = 779;
pub const S_BRAIN_DIE1: i32 = 780;
pub const S_BRAIN_DIE2: i32 = 781;
pub const S_BRAIN_DIE3: i32 = 782;
pub const S_BRAIN_DIE4: i32 = 783;
pub const S_BRAINEYE: i32 = 784;
pub const S_BRAINEYESEE: i32 = 785;
pub const S_BRAINEYE1: i32 = 786;
pub const S_SPAWN1: i32 = 787;
pub const S_SPAWN2: i32 = 788;
pub const S_SPAWN3: i32 = 789;
pub const S_SPAWN4: i32 = 790;
pub const S_SPAWNFIRE1: i32 = 791;
pub const S_SPAWNFIRE2: i32 = 792;
pub const S_SPAWNFIRE3: i32 = 793;
pub const S_SPAWNFIRE4: i32 = 794;
pub const S_SPAWNFIRE5: i32 = 795;
pub const S_SPAWNFIRE6: i32 = 796;
pub const S_SPAWNFIRE7: i32 = 797;
pub const S_SPAWNFIRE8: i32 = 798;
pub const S_BRAINEXPLODE1: i32 = 799;
pub const S_BRAINEXPLODE2: i32 = 800;
pub const S_BRAINEXPLODE3: i32 = 801;
pub const S_ARM1: i32 = 802;
pub const S_ARM1A: i32 = 803;
pub const S_ARM2: i32 = 804;
pub const S_ARM2A: i32 = 805;
pub const S_BAR1: i32 = 806;
pub const S_BAR2: i32 = 807;
pub const S_BEXP: i32 = 808;
pub const S_BEXP2: i32 = 809;
pub const S_BEXP3: i32 = 810;
pub const S_BEXP4: i32 = 811;
pub const S_BEXP5: i32 = 812;
pub const S_BBAR1: i32 = 813;
pub const S_BBAR2: i32 = 814;
pub const S_BBAR3: i32 = 815;
pub const S_BON1: i32 = 816;
pub const S_BON1A: i32 = 817;
pub const S_BON1B: i32 = 818;
pub const S_BON1C: i32 = 819;
pub const S_BON1D: i32 = 820;
pub const S_BON1E: i32 = 821;
pub const S_BON2: i32 = 822;
pub const S_BON2A: i32 = 823;
pub const S_BON2B: i32 = 824;
pub const S_BON2C: i32 = 825;
pub const S_BON2D: i32 = 826;
pub const S_BON2E: i32 = 827;
pub const S_BKEY: i32 = 828;
pub const S_BKEY2: i32 = 829;
pub const S_RKEY: i32 = 830;
pub const S_RKEY2: i32 = 831;
pub const S_YKEY: i32 = 832;
pub const S_YKEY2: i32 = 833;
pub const S_BSKULL: i32 = 834;
pub const S_BSKULL2: i32 = 835;
pub const S_RSKULL: i32 = 836;
pub const S_RSKULL2: i32 = 837;
pub const S_YSKULL: i32 = 838;
pub const S_YSKULL2: i32 = 839;
pub const S_STIM: i32 = 840;
pub const S_MEDI: i32 = 841;
pub const S_SOUL: i32 = 842;
pub const S_SOUL2: i32 = 843;
pub const S_SOUL3: i32 = 844;
pub const S_SOUL4: i32 = 845;
pub const S_SOUL5: i32 = 846;
pub const S_SOUL6: i32 = 847;
pub const S_PINV: i32 = 848;
pub const S_PINV2: i32 = 849;
pub const S_PINV3: i32 = 850;
pub const S_PINV4: i32 = 851;
pub const S_PSTR: i32 = 852;
pub const S_PINS: i32 = 853;
pub const S_PINS2: i32 = 854;
pub const S_PINS3: i32 = 855;
pub const S_PINS4: i32 = 856;
pub const S_MEGA: i32 = 857;
pub const S_MEGA2: i32 = 858;
pub const S_MEGA3: i32 = 859;
pub const S_MEGA4: i32 = 860;
pub const S_SUIT: i32 = 861;
pub const S_PMAP: i32 = 862;
pub const S_PMAP2: i32 = 863;
pub const S_PMAP3: i32 = 864;
pub const S_PMAP4: i32 = 865;
pub const S_PMAP5: i32 = 866;
pub const S_PMAP6: i32 = 867;
pub const S_PVIS: i32 = 868;
pub const S_PVIS2: i32 = 869;
pub const S_CLIP: i32 = 870;
pub const S_AMMO: i32 = 871;
pub const S_ROCK: i32 = 872;
pub const S_BROK: i32 = 873;
pub const S_CELL: i32 = 874;
pub const S_CELP: i32 = 875;
pub const S_SHEL: i32 = 876;
pub const S_SBOX: i32 = 877;
pub const S_BPAK: i32 = 878;
pub const S_BFUG: i32 = 879;
pub const S_MGUN: i32 = 880;
pub const S_CSAW: i32 = 881;
pub const S_LAUN: i32 = 882;
pub const S_PLAS: i32 = 883;
pub const S_SHOT: i32 = 884;
pub const S_SHOT2: i32 = 885;
pub const S_COLU: i32 = 886;
pub const S_STALAG: i32 = 887;
pub const S_BLOODYTWITCH: i32 = 888;
pub const S_BLOODYTWITCH2: i32 = 889;
pub const S_BLOODYTWITCH3: i32 = 890;
pub const S_BLOODYTWITCH4: i32 = 891;
pub const S_DEADTORSO: i32 = 892;
pub const S_DEADBOTTOM: i32 = 893;
pub const S_HEADSONSTICK: i32 = 894;
pub const S_GIBS: i32 = 895;
pub const S_HEADONASTICK: i32 = 896;
pub const S_HEADCANDLES: i32 = 897;
pub const S_HEADCANDLES2: i32 = 898;
pub const S_DEADSTICK: i32 = 899;
pub const S_LIVESTICK: i32 = 900;
pub const S_LIVESTICK2: i32 = 901;
pub const S_MEAT2: i32 = 902;
pub const S_MEAT3: i32 = 903;
pub const S_MEAT4: i32 = 904;
pub const S_MEAT5: i32 = 905;
pub const S_STALAGTITE: i32 = 906;
pub const S_TALLGRNCOL: i32 = 907;
pub const S_SHRTGRNCOL: i32 = 908;
pub const S_TALLREDCOL: i32 = 909;
pub const S_SHRTREDCOL: i32 = 910;
pub const S_CANDLESTIK: i32 = 911;
pub const S_CANDELABRA: i32 = 912;
pub const S_SKULLCOL: i32 = 913;
pub const S_TORCHTREE: i32 = 914;
pub const S_BIGTREE: i32 = 915;
pub const S_TECHPILLAR: i32 = 916;
pub const S_EVILEYE: i32 = 917;
pub const S_EVILEYE2: i32 = 918;
pub const S_EVILEYE3: i32 = 919;
pub const S_EVILEYE4: i32 = 920;
pub const S_FLOATSKULL: i32 = 921;
pub const S_FLOATSKULL2: i32 = 922;
pub const S_FLOATSKULL3: i32 = 923;
pub const S_HEARTCOL: i32 = 924;
pub const S_HEARTCOL2: i32 = 925;
pub const S_BLUETORCH: i32 = 926;
pub const S_BLUETORCH2: i32 = 927;
pub const S_BLUETORCH3: i32 = 928;
pub const S_BLUETORCH4: i32 = 929;
pub const S_GREENTORCH: i32 = 930;
pub const S_GREENTORCH2: i32 = 931;
pub const S_GREENTORCH3: i32 = 932;
pub const S_GREENTORCH4: i32 = 933;
pub const S_REDTORCH: i32 = 934;
pub const S_REDTORCH2: i32 = 935;
pub const S_REDTORCH3: i32 = 936;
pub const S_REDTORCH4: i32 = 937;
pub const S_BTORCHSHRT: i32 = 938;
pub const S_BTORCHSHRT2: i32 = 939;
pub const S_BTORCHSHRT3: i32 = 940;
pub const S_BTORCHSHRT4: i32 = 941;
pub const S_GTORCHSHRT: i32 = 942;
pub const S_GTORCHSHRT2: i32 = 943;
pub const S_GTORCHSHRT3: i32 = 944;
pub const S_GTORCHSHRT4: i32 = 945;
pub const S_RTORCHSHRT: i32 = 946;
pub const S_RTORCHSHRT2: i32 = 947;
pub const S_RTORCHSHRT3: i32 = 948;
pub const S_RTORCHSHRT4: i32 = 949;
pub const S_HANGNOGUTS: i32 = 950;
pub const S_HANGBNOBRAIN: i32 = 951;
pub const S_HANGTLOOKDN: i32 = 952;
pub const S_HANGTSKULL: i32 = 953;
pub const S_HANGTLOOKUP: i32 = 954;
pub const S_HANGTNOBRAIN: i32 = 955;
pub const S_COLONGIBS: i32 = 956;
pub const S_SMALLPOOL: i32 = 957;
pub const S_BRAINSTEM: i32 = 958;
pub const S_TECHLAMP: i32 = 959;
pub const S_TECHLAMP2: i32 = 960;
pub const S_TECHLAMP3: i32 = 961;
pub const S_TECHLAMP4: i32 = 962;
pub const S_TECH2LAMP: i32 = 963;
pub const S_TECH2LAMP2: i32 = 964;
pub const S_TECH2LAMP3: i32 = 965;
pub const S_TECH2LAMP4: i32 = 966;
pub const NUMSTATES: usize = 967;

// Kinds of thing.
pub const MT_PLAYER: usize = 0;
pub const MT_POSSESSED: usize = 1;
pub const MT_SHOTGUY: usize = 2;
pub const MT_VILE: usize = 3;
pub const MT_FIRE: usize = 4;
pub const MT_UNDEAD: usize = 5;
pub const MT_TRACER: usize = 6;
pub const MT_SMOKE: usize = 7;
pub const MT_FATSO: usize = 8;
pub const MT_FATSHOT: usize = 9;
pub const MT_CHAINGUY: usize = 10;
pub const MT_TROOP: usize = 11;
pub const MT_SERGEANT: usize = 12;
pub const MT_SHADOWS: usize = 13;
pub const MT_HEAD: usize = 14;
pub const MT_BRUISER: usize = 15;
pub const MT_BRUISERSHOT: usize = 16;
pub const MT_KNIGHT: usize = 17;
pub const MT_SKULL: usize = 18;
pub const MT_SPIDER: usize = 19;
pub const MT_BABY: usize = 20;
pub const MT_CYBORG: usize = 21;
pub const MT_PAIN: usize = 22;
pub const MT_WOLFSS: usize = 23;
pub const MT_KEEN: usize = 24;
pub const MT_BOSSBRAIN: usize = 25;
pub const MT_BOSSSPIT: usize = 26;
pub const MT_BOSSTARGET: usize = 27;
pub const MT_SPAWNSHOT: usize = 28;
pub const MT_SPAWNFIRE: usize = 29;
pub const MT_BARREL: usize = 30;
pub const MT_TROOPSHOT: usize = 31;
pub const MT_HEADSHOT: usize = 32;
pub const MT_ROCKET: usize = 33;
pub const MT_PLASMA: usize = 34;
pub const MT_BFG: usize = 35;
pub const MT_ARACHPLAZ: usize = 36;
pub const MT_PUFF: usize = 37;
pub const MT_BLOOD: usize = 38;
pub const MT_TFOG: usize = 39;
pub const MT_IFOG: usize = 40;
pub const MT_TELEPORTMAN: usize = 41;
pub const MT_EXTRABFG: usize = 42;
pub const MT_MISC0: usize = 43;
pub const MT_MISC1: usize = 44;
pub const MT_MISC2: usize = 45;
pub const MT_MISC3: usize = 46;
pub const MT_MISC4: usize = 47;
pub const MT_MISC5: usize = 48;
pub const MT_MISC6: usize = 49;
pub const MT_MISC7: usize = 50;
pub const MT_MISC8: usize = 51;
pub const MT_MISC9: usize = 52;
pub const MT_MISC10: usize = 53;
pub const MT_MISC11: usize = 54;
pub const MT_MISC12: usize = 55;
pub const MT_INV: usize = 56;
pub const MT_MISC13: usize = 57;
pub const MT_INS: usize = 58;
pub const MT_MISC14: usize = 59;
pub const MT_MISC15: usize = 60;
pub const MT_MISC16: usize = 61;
pub const MT_MEGA: usize = 62;
pub const MT_CLIP: usize = 63;
pub const MT_MISC17: usize = 64;
pub const MT_MISC18: usize = 65;
pub const MT_MISC19: usize = 66;
pub const MT_MISC20: usize = 67;
pub const MT_MISC21: usize = 68;
pub const MT_MISC22: usize = 69;
pub const MT_MISC23: usize = 70;
pub const MT_MISC24: usize = 71;
pub const MT_MISC25: usize = 72;
pub const MT_CHAINGUN: usize = 73;
pub const MT_MISC26: usize = 74;
pub const MT_MISC27: usize = 75;
pub const MT_MISC28: usize = 76;
pub const MT_SHOTGUN: usize = 77;
pub const MT_SUPERSHOTGUN: usize = 78;
pub const MT_MISC29: usize = 79;
pub const MT_MISC30: usize = 80;
pub const MT_MISC31: usize = 81;
pub const MT_MISC32: usize = 82;
pub const MT_MISC33: usize = 83;
pub const MT_MISC34: usize = 84;
pub const MT_MISC35: usize = 85;
pub const MT_MISC36: usize = 86;
pub const MT_MISC37: usize = 87;
pub const MT_MISC38: usize = 88;
pub const MT_MISC39: usize = 89;
pub const MT_MISC40: usize = 90;
pub const MT_MISC41: usize = 91;
pub const MT_MISC42: usize = 92;
pub const MT_MISC43: usize = 93;
pub const MT_MISC44: usize = 94;
pub const MT_MISC45: usize = 95;
pub const MT_MISC46: usize = 96;
pub const MT_MISC47: usize = 97;
pub const MT_MISC48: usize = 98;
pub const MT_MISC49: usize = 99;
pub const MT_MISC50: usize = 100;
pub const MT_MISC51: usize = 101;
pub const MT_MISC52: usize = 102;
pub const MT_MISC53: usize = 103;
pub const MT_MISC54: usize = 104;
pub const MT_MISC55: usize = 105;
pub const MT_MISC56: usize = 106;
pub const MT_MISC57: usize = 107;
pub const MT_MISC58: usize = 108;
pub const MT_MISC59: usize = 109;
pub const MT_MISC60: usize = 110;
pub const MT_MISC61: usize = 111;
pub const MT_MISC62: usize = 112;
pub const MT_MISC63: usize = 113;
pub const MT_MISC64: usize = 114;
pub const MT_MISC65: usize = 115;
pub const MT_MISC66: usize = 116;
pub const MT_MISC67: usize = 117;
pub const MT_MISC68: usize = 118;
pub const MT_MISC69: usize = 119;
pub const MT_MISC70: usize = 120;
pub const MT_MISC71: usize = 121;
pub const MT_MISC72: usize = 122;
pub const MT_MISC73: usize = 123;
pub const MT_MISC74: usize = 124;
pub const MT_MISC75: usize = 125;
pub const MT_MISC76: usize = 126;
pub const MT_MISC77: usize = 127;
pub const MT_MISC78: usize = 128;
pub const MT_MISC79: usize = 129;
pub const MT_MISC80: usize = 130;
pub const MT_MISC81: usize = 131;
pub const MT_MISC82: usize = 132;
pub const MT_MISC83: usize = 133;
pub const MT_MISC84: usize = 134;
pub const MT_MISC85: usize = 135;
pub const MT_MISC86: usize = 136;
pub const NUMMOBJTYPES: usize = 137;

/// The bits of `State::frame` that are the frame's number.
pub const FF_FRAMEMASK: i32 = 0x7fff;
/// The bit of `State::frame` for a picture that is always bright.
pub const FF_FULLBRIGHT: i32 = 0x8000;

// Thing flags (`mobjflag_t` in p_mobj.h, which describes them).
pub const MF_SPECIAL: i32 = 1;
pub const MF_SOLID: i32 = 2;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_AMBUSH: i32 = 32;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_JUSTATTACKED: i32 = 128;
pub const MF_SPAWNCEILING: i32 = 256;
pub const MF_NOGRAVITY: i32 = 512;
pub const MF_DROPOFF: i32 = 0x400;
pub const MF_PICKUP: i32 = 0x800;
pub const MF_NOCLIP: i32 = 0x1000;
pub const MF_SLIDE: i32 = 0x2000;
pub const MF_FLOAT: i32 = 0x4000;
pub const MF_TELEPORT: i32 = 0x8000;
pub const MF_MISSILE: i32 = 0x10000;
pub const MF_DROPPED: i32 = 0x20000;
pub const MF_SHADOW: i32 = 0x40000;
pub const MF_NOBLOOD: i32 = 0x80000;
pub const MF_CORPSE: i32 = 0x100000;
pub const MF_INFLOAT: i32 = 0x200000;
pub const MF_COUNTKILL: i32 = 0x400000;
pub const MF_COUNTITEM: i32 = 0x800000;
pub const MF_SKULLFLY: i32 = 0x1000000;
pub const MF_NOTDMATCH: i32 = 0x2000000;
pub const MF_TRANSLATION: i32 = 0xc000000;
/// Shift from the flags to the player colour in `MF_TRANSLATION`.
pub const MF_TRANSSHIFT: u32 = 26;

/// What a state does when a thing or a weapon enters it: the original's `A_`
/// functions, without the prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Light0,
    WeaponReady,
    Lower,
    Raise,
    Punch,
    ReFire,
    FirePistol,
    Light1,
    FireShotgun,
    Light2,
    FireShotgun2,
    CheckReload,
    OpenShotgun2,
    LoadShotgun2,
    CloseShotgun2,
    FireCGun,
    GunFlash,
    FireMissile,
    Saw,
    FirePlasma,
    BFGsound,
    FireBFG,
    BFGSpray,
    Explode,
    Pain,
    PlayerScream,
    Fall,
    XScream,
    Look,
    Chase,
    FaceTarget,
    PosAttack,
    Scream,
    SPosAttack,
    VileChase,
    VileStart,
    VileTarget,
    VileAttack,
    StartFire,
    Fire,
    FireCrackle,
    Tracer,
    SkelWhoosh,
    SkelFist,
    SkelMissile,
    FatRaise,
    FatAttack1,
    FatAttack2,
    FatAttack3,
    BossDeath,
    CPosAttack,
    CPosRefire,
    TroopAttack,
    SargAttack,
    HeadAttack,
    BruisAttack,
    SkullAttack,
    Metal,
    SpidRefire,
    BabyMetal,
    BspiAttack,
    Hoof,
    CyberAttack,
    PainAttack,
    PainDie,
    KeenDie,
    BrainPain,
    BrainScream,
    BrainDie,
    BrainAwake,
    BrainSpit,
    SpawnSound,
    SpawnFly,
    BrainExplode,
}

/// `state_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    pub sprite: i32,
    /// The picture; bit 15 set means full brightness.
    pub frame: i32,
    /// How long it lasts; -1 is for ever.
    pub tics: i32,
    pub action: Option<Action>,
    pub nextstate: i32,
    pub misc1: i32,
    pub misc2: i32,
}

/// `mobjinfo_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MobjInfo {
    pub doomednum: i32,
    pub spawnstate: i32,
    pub spawnhealth: i32,
    pub seestate: i32,
    pub seesound: i32,
    pub reactiontime: i32,
    pub attacksound: i32,
    pub painstate: i32,
    pub painchance: i32,
    pub painsound: i32,
    pub meleestate: i32,
    pub missilestate: i32,
    pub deathstate: i32,
    pub xdeathstate: i32,
    pub deathsound: i32,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: i32,
    pub flags: i32,
    pub raisestate: i32,
}

const ZERO: MobjInfo = MobjInfo {
    doomednum: 0,
    spawnstate: 0,
    spawnhealth: 0,
    seestate: 0,
    seesound: 0,
    reactiontime: 0,
    attacksound: 0,
    painstate: 0,
    painchance: 0,
    painsound: 0,
    meleestate: 0,
    missilestate: 0,
    deathstate: 0,
    xdeathstate: 0,
    deathsound: 0,
    speed: 0,
    radius: 0,
    height: 0,
    mass: 0,
    damage: 0,
    activesound: 0,
    flags: 0,
    raisestate: 0,
};

const fn s(
    sprite: i32,
    frame: i32,
    tics: i32,
    action: Option<Action>,
    nextstate: i32,
) -> State {
    State {
        sprite,
        frame,
        tics,
        action,
        nextstate,
        misc1: 0,
        misc2: 0,
    }
}

const fn a(action: Action) -> Option<Action> {
    Some(action)
}

/// The original's `states`, in the order of the `S_` numbers.
#[rustfmt::skip]
pub const STATES: [State; NUMSTATES] = [
    s(SPR_TROO, 0, -1, None, S_NULL), // S_NULL
    s(SPR_SHTG, 4, 0, a(Action::Light0), S_NULL), // S_LIGHTDONE
    s(SPR_PUNG, 0, 1, a(Action::WeaponReady), S_PUNCH), // S_PUNCH
    s(SPR_PUNG, 0, 1, a(Action::Lower), S_PUNCHDOWN), // S_PUNCHDOWN
    s(SPR_PUNG, 0, 1, a(Action::Raise), S_PUNCHUP), // S_PUNCHUP
    s(SPR_PUNG, 1, 4, None, S_PUNCH2), // S_PUNCH1
    s(SPR_PUNG, 2, 4, a(Action::Punch), S_PUNCH3), // S_PUNCH2
    s(SPR_PUNG, 3, 5, None, S_PUNCH4), // S_PUNCH3
    s(SPR_PUNG, 2, 4, None, S_PUNCH5), // S_PUNCH4
    s(SPR_PUNG, 1, 5, a(Action::ReFire), S_PUNCH), // S_PUNCH5
    s(SPR_PISG, 0, 1, a(Action::WeaponReady), S_PISTOL), // S_PISTOL
    s(SPR_PISG, 0, 1, a(Action::Lower), S_PISTOLDOWN), // S_PISTOLDOWN
    s(SPR_PISG, 0, 1, a(Action::Raise), S_PISTOLUP), // S_PISTOLUP
    s(SPR_PISG, 0, 4, None, S_PISTOL2), // S_PISTOL1
    s(SPR_PISG, 1, 6, a(Action::FirePistol), S_PISTOL3), // S_PISTOL2
    s(SPR_PISG, 2, 4, None, S_PISTOL4), // S_PISTOL3
    s(SPR_PISG, 1, 5, a(Action::ReFire), S_PISTOL), // S_PISTOL4
    s(SPR_PISF, 32768, 7, a(Action::Light1), S_LIGHTDONE), // S_PISTOLFLASH
    s(SPR_SHTG, 0, 1, a(Action::WeaponReady), S_SGUN), // S_SGUN
    s(SPR_SHTG, 0, 1, a(Action::Lower), S_SGUNDOWN), // S_SGUNDOWN
    s(SPR_SHTG, 0, 1, a(Action::Raise), S_SGUNUP), // S_SGUNUP
    s(SPR_SHTG, 0, 3, None, S_SGUN2), // S_SGUN1
    s(SPR_SHTG, 0, 7, a(Action::FireShotgun), S_SGUN3), // S_SGUN2
    s(SPR_SHTG, 1, 5, None, S_SGUN4), // S_SGUN3
    s(SPR_SHTG, 2, 5, None, S_SGUN5), // S_SGUN4
    s(SPR_SHTG, 3, 4, None, S_SGUN6), // S_SGUN5
    s(SPR_SHTG, 2, 5, None, S_SGUN7), // S_SGUN6
    s(SPR_SHTG, 1, 5, None, S_SGUN8), // S_SGUN7
    s(SPR_SHTG, 0, 3, None, S_SGUN9), // S_SGUN8
    s(SPR_SHTG, 0, 7, a(Action::ReFire), S_SGUN), // S_SGUN9
    s(SPR_SHTF, 32768, 4, a(Action::Light1), S_SGUNFLASH2), // S_SGUNFLASH1
    s(SPR_SHTF, 32769, 3, a(Action::Light2), S_LIGHTDONE), // S_SGUNFLASH2
    s(SPR_SHT2, 0, 1, a(Action::WeaponReady), S_DSGUN), // S_DSGUN
    s(SPR_SHT2, 0, 1, a(Action::Lower), S_DSGUNDOWN), // S_DSGUNDOWN
    s(SPR_SHT2, 0, 1, a(Action::Raise), S_DSGUNUP), // S_DSGUNUP
    s(SPR_SHT2, 0, 3, None, S_DSGUN2), // S_DSGUN1
    s(SPR_SHT2, 0, 7, a(Action::FireShotgun2), S_DSGUN3), // S_DSGUN2
    s(SPR_SHT2, 1, 7, None, S_DSGUN4), // S_DSGUN3
    s(SPR_SHT2, 2, 7, a(Action::CheckReload), S_DSGUN5), // S_DSGUN4
    s(SPR_SHT2, 3, 7, a(Action::OpenShotgun2), S_DSGUN6), // S_DSGUN5
    s(SPR_SHT2, 4, 7, None, S_DSGUN7), // S_DSGUN6
    s(SPR_SHT2, 5, 7, a(Action::LoadShotgun2), S_DSGUN8), // S_DSGUN7
    s(SPR_SHT2, 6, 6, None, S_DSGUN9), // S_DSGUN8
    s(SPR_SHT2, 7, 6, a(Action::CloseShotgun2), S_DSGUN10), // S_DSGUN9
    s(SPR_SHT2, 0, 5, a(Action::ReFire), S_DSGUN), // S_DSGUN10
    s(SPR_SHT2, 1, 7, None, S_DSNR2), // S_DSNR1
    s(SPR_SHT2, 0, 3, None, S_DSGUNDOWN), // S_DSNR2
    s(SPR_SHT2, 32776, 5, a(Action::Light1), S_DSGUNFLASH2), // S_DSGUNFLASH1
    s(SPR_SHT2, 32777, 4, a(Action::Light2), S_LIGHTDONE), // S_DSGUNFLASH2
    s(SPR_CHGG, 0, 1, a(Action::WeaponReady), S_CHAIN), // S_CHAIN
    s(SPR_CHGG, 0, 1, a(Action::Lower), S_CHAINDOWN), // S_CHAINDOWN
    s(SPR_CHGG, 0, 1, a(Action::Raise), S_CHAINUP), // S_CHAINUP
    s(SPR_CHGG, 0, 4, a(Action::FireCGun), S_CHAIN2), // S_CHAIN1
    s(SPR_CHGG, 1, 4, a(Action::FireCGun), S_CHAIN3), // S_CHAIN2
    s(SPR_CHGG, 1, 0, a(Action::ReFire), S_CHAIN), // S_CHAIN3
    s(SPR_CHGF, 32768, 5, a(Action::Light1), S_LIGHTDONE), // S_CHAINFLASH1
    s(SPR_CHGF, 32769, 5, a(Action::Light2), S_LIGHTDONE), // S_CHAINFLASH2
    s(SPR_MISG, 0, 1, a(Action::WeaponReady), S_MISSILE), // S_MISSILE
    s(SPR_MISG, 0, 1, a(Action::Lower), S_MISSILEDOWN), // S_MISSILEDOWN
    s(SPR_MISG, 0, 1, a(Action::Raise), S_MISSILEUP), // S_MISSILEUP
    s(SPR_MISG, 1, 8, a(Action::GunFlash), S_MISSILE2), // S_MISSILE1
    s(SPR_MISG, 1, 12, a(Action::FireMissile), S_MISSILE3), // S_MISSILE2
    s(SPR_MISG, 1, 0, a(Action::ReFire), S_MISSILE), // S_MISSILE3
    s(SPR_MISF, 32768, 3, a(Action::Light1), S_MISSILEFLASH2), // S_MISSILEFLASH1
    s(SPR_MISF, 32769, 4, None, S_MISSILEFLASH3), // S_MISSILEFLASH2
    s(SPR_MISF, 32770, 4, a(Action::Light2), S_MISSILEFLASH4), // S_MISSILEFLASH3
    s(SPR_MISF, 32771, 4, a(Action::Light2), S_LIGHTDONE), // S_MISSILEFLASH4
    s(SPR_SAWG, 2, 4, a(Action::WeaponReady), S_SAWB), // S_SAW
    s(SPR_SAWG, 3, 4, a(Action::WeaponReady), S_SAW), // S_SAWB
    s(SPR_SAWG, 2, 1, a(Action::Lower), S_SAWDOWN), // S_SAWDOWN
    s(SPR_SAWG, 2, 1, a(Action::Raise), S_SAWUP), // S_SAWUP
    s(SPR_SAWG, 0, 4, a(Action::Saw), S_SAW2), // S_SAW1
    s(SPR_SAWG, 1, 4, a(Action::Saw), S_SAW3), // S_SAW2
    s(SPR_SAWG, 1, 0, a(Action::ReFire), S_SAW), // S_SAW3
    s(SPR_PLSG, 0, 1, a(Action::WeaponReady), S_PLASMA), // S_PLASMA
    s(SPR_PLSG, 0, 1, a(Action::Lower), S_PLASMADOWN), // S_PLASMADOWN
    s(SPR_PLSG, 0, 1, a(Action::Raise), S_PLASMAUP), // S_PLASMAUP
    s(SPR_PLSG, 0, 3, a(Action::FirePlasma), S_PLASMA2), // S_PLASMA1
    s(SPR_PLSG, 1, 20, a(Action::ReFire), S_PLASMA), // S_PLASMA2
    s(SPR_PLSF, 32768, 4, a(Action::Light1), S_LIGHTDONE), // S_PLASMAFLASH1
    s(SPR_PLSF, 32769, 4, a(Action::Light1), S_LIGHTDONE), // S_PLASMAFLASH2
    s(SPR_BFGG, 0, 1, a(Action::WeaponReady), S_BFG), // S_BFG
    s(SPR_BFGG, 0, 1, a(Action::Lower), S_BFGDOWN), // S_BFGDOWN
    s(SPR_BFGG, 0, 1, a(Action::Raise), S_BFGUP), // S_BFGUP
    s(SPR_BFGG, 0, 20, a(Action::BFGsound), S_BFG2), // S_BFG1
    s(SPR_BFGG, 1, 10, a(Action::GunFlash), S_BFG3), // S_BFG2
    s(SPR_BFGG, 1, 10, a(Action::FireBFG), S_BFG4), // S_BFG3
    s(SPR_BFGG, 1, 20, a(Action::ReFire), S_BFG), // S_BFG4
    s(SPR_BFGF, 32768, 11, a(Action::Light1), S_BFGFLASH2), // S_BFGFLASH1
    s(SPR_BFGF, 32769, 6, a(Action::Light2), S_LIGHTDONE), // S_BFGFLASH2
    s(SPR_BLUD, 2, 8, None, S_BLOOD2), // S_BLOOD1
    s(SPR_BLUD, 1, 8, None, S_BLOOD3), // S_BLOOD2
    s(SPR_BLUD, 0, 8, None, S_NULL), // S_BLOOD3
    s(SPR_PUFF, 32768, 4, None, S_PUFF2), // S_PUFF1
    s(SPR_PUFF, 1, 4, None, S_PUFF3), // S_PUFF2
    s(SPR_PUFF, 2, 4, None, S_PUFF4), // S_PUFF3
    s(SPR_PUFF, 3, 4, None, S_NULL), // S_PUFF4
    s(SPR_BAL1, 32768, 4, None, S_TBALL2), // S_TBALL1
    s(SPR_BAL1, 32769, 4, None, S_TBALL1), // S_TBALL2
    s(SPR_BAL1, 32770, 6, None, S_TBALLX2), // S_TBALLX1
    s(SPR_BAL1, 32771, 6, None, S_TBALLX3), // S_TBALLX2
    s(SPR_BAL1, 32772, 6, None, S_NULL), // S_TBALLX3
    s(SPR_BAL2, 32768, 4, None, S_RBALL2), // S_RBALL1
    s(SPR_BAL2, 32769, 4, None, S_RBALL1), // S_RBALL2
    s(SPR_BAL2, 32770, 6, None, S_RBALLX2), // S_RBALLX1
    s(SPR_BAL2, 32771, 6, None, S_RBALLX3), // S_RBALLX2
    s(SPR_BAL2, 32772, 6, None, S_NULL), // S_RBALLX3
    s(SPR_PLSS, 32768, 6, None, S_PLASBALL2), // S_PLASBALL
    s(SPR_PLSS, 32769, 6, None, S_PLASBALL), // S_PLASBALL2
    s(SPR_PLSE, 32768, 4, None, S_PLASEXP2), // S_PLASEXP
    s(SPR_PLSE, 32769, 4, None, S_PLASEXP3), // S_PLASEXP2
    s(SPR_PLSE, 32770, 4, None, S_PLASEXP4), // S_PLASEXP3
    s(SPR_PLSE, 32771, 4, None, S_PLASEXP5), // S_PLASEXP4
    s(SPR_PLSE, 32772, 4, None, S_NULL), // S_PLASEXP5
    s(SPR_MISL, 32768, 1, None, S_ROCKET), // S_ROCKET
    s(SPR_BFS1, 32768, 4, None, S_BFGSHOT2), // S_BFGSHOT
    s(SPR_BFS1, 32769, 4, None, S_BFGSHOT), // S_BFGSHOT2
    s(SPR_BFE1, 32768, 8, None, S_BFGLAND2), // S_BFGLAND
    s(SPR_BFE1, 32769, 8, None, S_BFGLAND3), // S_BFGLAND2
    s(SPR_BFE1, 32770, 8, a(Action::BFGSpray), S_BFGLAND4), // S_BFGLAND3
    s(SPR_BFE1, 32771, 8, None, S_BFGLAND5), // S_BFGLAND4
    s(SPR_BFE1, 32772, 8, None, S_BFGLAND6), // S_BFGLAND5
    s(SPR_BFE1, 32773, 8, None, S_NULL), // S_BFGLAND6
    s(SPR_BFE2, 32768, 8, None, S_BFGEXP2), // S_BFGEXP
    s(SPR_BFE2, 32769, 8, None, S_BFGEXP3), // S_BFGEXP2
    s(SPR_BFE2, 32770, 8, None, S_BFGEXP4), // S_BFGEXP3
    s(SPR_BFE2, 32771, 8, None, S_NULL), // S_BFGEXP4
    s(SPR_MISL, 32769, 8, a(Action::Explode), S_EXPLODE2), // S_EXPLODE1
    s(SPR_MISL, 32770, 6, None, S_EXPLODE3), // S_EXPLODE2
    s(SPR_MISL, 32771, 4, None, S_NULL), // S_EXPLODE3
    s(SPR_TFOG, 32768, 6, None, S_TFOG01), // S_TFOG
    s(SPR_TFOG, 32769, 6, None, S_TFOG02), // S_TFOG01
    s(SPR_TFOG, 32768, 6, None, S_TFOG2), // S_TFOG02
    s(SPR_TFOG, 32769, 6, None, S_TFOG3), // S_TFOG2
    s(SPR_TFOG, 32770, 6, None, S_TFOG4), // S_TFOG3
    s(SPR_TFOG, 32771, 6, None, S_TFOG5), // S_TFOG4
    s(SPR_TFOG, 32772, 6, None, S_TFOG6), // S_TFOG5
    s(SPR_TFOG, 32773, 6, None, S_TFOG7), // S_TFOG6
    s(SPR_TFOG, 32774, 6, None, S_TFOG8), // S_TFOG7
    s(SPR_TFOG, 32775, 6, None, S_TFOG9), // S_TFOG8
    s(SPR_TFOG, 32776, 6, None, S_TFOG10), // S_TFOG9
    s(SPR_TFOG, 32777, 6, None, S_NULL), // S_TFOG10
    s(SPR_IFOG, 32768, 6, None, S_IFOG01), // S_IFOG
    s(SPR_IFOG, 32769, 6, None, S_IFOG02), // S_IFOG01
    s(SPR_IFOG, 32768, 6, None, S_IFOG2), // S_IFOG02
    s(SPR_IFOG, 32769, 6, None, S_IFOG3), // S_IFOG2
    s(SPR_IFOG, 32770, 6, None, S_IFOG4), // S_IFOG3
    s(SPR_IFOG, 32771, 6, None, S_IFOG5), // S_IFOG4
    s(SPR_IFOG, 32772, 6, None, S_NULL), // S_IFOG5
    s(SPR_PLAY, 0, -1, None, S_NULL), // S_PLAY
    s(SPR_PLAY, 0, 4, None, S_PLAY_RUN2), // S_PLAY_RUN1
    s(SPR_PLAY, 1, 4, None, S_PLAY_RUN3), // S_PLAY_RUN2
    s(SPR_PLAY, 2, 4, None, S_PLAY_RUN4), // S_PLAY_RUN3
    s(SPR_PLAY, 3, 4, None, S_PLAY_RUN1), // S_PLAY_RUN4
    s(SPR_PLAY, 4, 12, None, S_PLAY), // S_PLAY_ATK1
    s(SPR_PLAY, 32773, 6, None, S_PLAY_ATK1), // S_PLAY_ATK2
    s(SPR_PLAY, 6, 4, None, S_PLAY_PAIN2), // S_PLAY_PAIN
    s(SPR_PLAY, 6, 4, a(Action::Pain), S_PLAY), // S_PLAY_PAIN2
    s(SPR_PLAY, 7, 10, None, S_PLAY_DIE2), // S_PLAY_DIE1
    s(SPR_PLAY, 8, 10, a(Action::PlayerScream), S_PLAY_DIE3), // S_PLAY_DIE2
    s(SPR_PLAY, 9, 10, a(Action::Fall), S_PLAY_DIE4), // S_PLAY_DIE3
    s(SPR_PLAY, 10, 10, None, S_PLAY_DIE5), // S_PLAY_DIE4
    s(SPR_PLAY, 11, 10, None, S_PLAY_DIE6), // S_PLAY_DIE5
    s(SPR_PLAY, 12, 10, None, S_PLAY_DIE7), // S_PLAY_DIE6
    s(SPR_PLAY, 13, -1, None, S_NULL), // S_PLAY_DIE7
    s(SPR_PLAY, 14, 5, None, S_PLAY_XDIE2), // S_PLAY_XDIE1
    s(SPR_PLAY, 15, 5, a(Action::XScream), S_PLAY_XDIE3), // S_PLAY_XDIE2
    s(SPR_PLAY, 16, 5, a(Action::Fall), S_PLAY_XDIE4), // S_PLAY_XDIE3
    s(SPR_PLAY, 17, 5, None, S_PLAY_XDIE5), // S_PLAY_XDIE4
    s(SPR_PLAY, 18, 5, None, S_PLAY_XDIE6), // S_PLAY_XDIE5
    s(SPR_PLAY, 19, 5, None, S_PLAY_XDIE7), // S_PLAY_XDIE6
    s(SPR_PLAY, 20, 5, None, S_PLAY_XDIE8), // S_PLAY_XDIE7
    s(SPR_PLAY, 21, 5, None, S_PLAY_XDIE9), // S_PLAY_XDIE8
    s(SPR_PLAY, 22, -1, None, S_NULL), // S_PLAY_XDIE9
    s(SPR_POSS, 0, 10, a(Action::Look), S_POSS_STND2), // S_POSS_STND
    s(SPR_POSS, 1, 10, a(Action::Look), S_POSS_STND), // S_POSS_STND2
    s(SPR_POSS, 0, 4, a(Action::Chase), S_POSS_RUN2), // S_POSS_RUN1
    s(SPR_POSS, 0, 4, a(Action::Chase), S_POSS_RUN3), // S_POSS_RUN2
    s(SPR_POSS, 1, 4, a(Action::Chase), S_POSS_RUN4), // S_POSS_RUN3
    s(SPR_POSS, 1, 4, a(Action::Chase), S_POSS_RUN5), // S_POSS_RUN4
    s(SPR_POSS, 2, 4, a(Action::Chase), S_POSS_RUN6), // S_POSS_RUN5
    s(SPR_POSS, 2, 4, a(Action::Chase), S_POSS_RUN7), // S_POSS_RUN6
    s(SPR_POSS, 3, 4, a(Action::Chase), S_POSS_RUN8), // S_POSS_RUN7
    s(SPR_POSS, 3, 4, a(Action::Chase), S_POSS_RUN1), // S_POSS_RUN8
    s(SPR_POSS, 4, 10, a(Action::FaceTarget), S_POSS_ATK2), // S_POSS_ATK1
    s(SPR_POSS, 5, 8, a(Action::PosAttack), S_POSS_ATK3), // S_POSS_ATK2
    s(SPR_POSS, 4, 8, None, S_POSS_RUN1), // S_POSS_ATK3
    s(SPR_POSS, 6, 3, None, S_POSS_PAIN2), // S_POSS_PAIN
    s(SPR_POSS, 6, 3, a(Action::Pain), S_POSS_RUN1), // S_POSS_PAIN2
    s(SPR_POSS, 7, 5, None, S_POSS_DIE2), // S_POSS_DIE1
    s(SPR_POSS, 8, 5, a(Action::Scream), S_POSS_DIE3), // S_POSS_DIE2
    s(SPR_POSS, 9, 5, a(Action::Fall), S_POSS_DIE4), // S_POSS_DIE3
    s(SPR_POSS, 10, 5, None, S_POSS_DIE5), // S_POSS_DIE4
    s(SPR_POSS, 11, -1, None, S_NULL), // S_POSS_DIE5
    s(SPR_POSS, 12, 5, None, S_POSS_XDIE2), // S_POSS_XDIE1
    s(SPR_POSS, 13, 5, a(Action::XScream), S_POSS_XDIE3), // S_POSS_XDIE2
    s(SPR_POSS, 14, 5, a(Action::Fall), S_POSS_XDIE4), // S_POSS_XDIE3
    s(SPR_POSS, 15, 5, None, S_POSS_XDIE5), // S_POSS_XDIE4
    s(SPR_POSS, 16, 5, None, S_POSS_XDIE6), // S_POSS_XDIE5
    s(SPR_POSS, 17, 5, None, S_POSS_XDIE7), // S_POSS_XDIE6
    s(SPR_POSS, 18, 5, None, S_POSS_XDIE8), // S_POSS_XDIE7
    s(SPR_POSS, 19, 5, None, S_POSS_XDIE9), // S_POSS_XDIE8
    s(SPR_POSS, 20, -1, None, S_NULL), // S_POSS_XDIE9
    s(SPR_POSS, 10, 5, None, S_POSS_RAISE2), // S_POSS_RAISE1
    s(SPR_POSS, 9, 5, None, S_POSS_RAISE3), // S_POSS_RAISE2
    s(SPR_POSS, 8, 5, None, S_POSS_RAISE4), // S_POSS_RAISE3
    s(SPR_POSS, 7, 5, None, S_POSS_RUN1), // S_POSS_RAISE4
    s(SPR_SPOS, 0, 10, a(Action::Look), S_SPOS_STND2), // S_SPOS_STND
    s(SPR_SPOS, 1, 10, a(Action::Look), S_SPOS_STND), // S_SPOS_STND2
    s(SPR_SPOS, 0, 3, a(Action::Chase), S_SPOS_RUN2), // S_SPOS_RUN1
    s(SPR_SPOS, 0, 3, a(Action::Chase), S_SPOS_RUN3), // S_SPOS_RUN2
    s(SPR_SPOS, 1, 3, a(Action::Chase), S_SPOS_RUN4), // S_SPOS_RUN3
    s(SPR_SPOS, 1, 3, a(Action::Chase), S_SPOS_RUN5), // S_SPOS_RUN4
    s(SPR_SPOS, 2, 3, a(Action::Chase), S_SPOS_RUN6), // S_SPOS_RUN5
    s(SPR_SPOS, 2, 3, a(Action::Chase), S_SPOS_RUN7), // S_SPOS_RUN6
    s(SPR_SPOS, 3, 3, a(Action::Chase), S_SPOS_RUN8), // S_SPOS_RUN7
    s(SPR_SPOS, 3, 3, a(Action::Chase), S_SPOS_RUN1), // S_SPOS_RUN8
    s(SPR_SPOS, 4, 10, a(Action::FaceTarget), S_SPOS_ATK2), // S_SPOS_ATK1
    s(SPR_SPOS, 32773, 10, a(Action::SPosAttack), S_SPOS_ATK3), // S_SPOS_ATK2
    s(SPR_SPOS, 4, 10, None, S_SPOS_RUN1), // S_SPOS_ATK3
    s(SPR_SPOS, 6, 3, None, S_SPOS_PAIN2), // S_SPOS_PAIN
    s(SPR_SPOS, 6, 3, a(Action::Pain), S_SPOS_RUN1), // S_SPOS_PAIN2
    s(SPR_SPOS, 7, 5, None, S_SPOS_DIE2), // S_SPOS_DIE1
    s(SPR_SPOS, 8, 5, a(Action::Scream), S_SPOS_DIE3), // S_SPOS_DIE2
    s(SPR_SPOS, 9, 5, a(Action::Fall), S_SPOS_DIE4), // S_SPOS_DIE3
    s(SPR_SPOS, 10, 5, None, S_SPOS_DIE5), // S_SPOS_DIE4
    s(SPR_SPOS, 11, -1, None, S_NULL), // S_SPOS_DIE5
    s(SPR_SPOS, 12, 5, None, S_SPOS_XDIE2), // S_SPOS_XDIE1
    s(SPR_SPOS, 13, 5, a(Action::XScream), S_SPOS_XDIE3), // S_SPOS_XDIE2
    s(SPR_SPOS, 14, 5, a(Action::Fall), S_SPOS_XDIE4), // S_SPOS_XDIE3
    s(SPR_SPOS, 15, 5, None, S_SPOS_XDIE5), // S_SPOS_XDIE4
    s(SPR_SPOS, 16, 5, None, S_SPOS_XDIE6), // S_SPOS_XDIE5
    s(SPR_SPOS, 17, 5, None, S_SPOS_XDIE7), // S_SPOS_XDIE6
    s(SPR_SPOS, 18, 5, None, S_SPOS_XDIE8), // S_SPOS_XDIE7
    s(SPR_SPOS, 19, 5, None, S_SPOS_XDIE9), // S_SPOS_XDIE8
    s(SPR_SPOS, 20, -1, None, S_NULL), // S_SPOS_XDIE9
    s(SPR_SPOS, 11, 5, None, S_SPOS_RAISE2), // S_SPOS_RAISE1
    s(SPR_SPOS, 10, 5, None, S_SPOS_RAISE3), // S_SPOS_RAISE2
    s(SPR_SPOS, 9, 5, None, S_SPOS_RAISE4), // S_SPOS_RAISE3
    s(SPR_SPOS, 8, 5, None, S_SPOS_RAISE5), // S_SPOS_RAISE4
    s(SPR_SPOS, 7, 5, None, S_SPOS_RUN1), // S_SPOS_RAISE5
    s(SPR_VILE, 0, 10, a(Action::Look), S_VILE_STND2), // S_VILE_STND
    s(SPR_VILE, 1, 10, a(Action::Look), S_VILE_STND), // S_VILE_STND2
    s(SPR_VILE, 0, 2, a(Action::VileChase), S_VILE_RUN2), // S_VILE_RUN1
    s(SPR_VILE, 0, 2, a(Action::VileChase), S_VILE_RUN3), // S_VILE_RUN2
    s(SPR_VILE, 1, 2, a(Action::VileChase), S_VILE_RUN4), // S_VILE_RUN3
    s(SPR_VILE, 1, 2, a(Action::VileChase), S_VILE_RUN5), // S_VILE_RUN4
    s(SPR_VILE, 2, 2, a(Action::VileChase), S_VILE_RUN6), // S_VILE_RUN5
    s(SPR_VILE, 2, 2, a(Action::VileChase), S_VILE_RUN7), // S_VILE_RUN6
    s(SPR_VILE, 3, 2, a(Action::VileChase), S_VILE_RUN8), // S_VILE_RUN7
    s(SPR_VILE, 3, 2, a(Action::VileChase), S_VILE_RUN9), // S_VILE_RUN8
    s(SPR_VILE, 4, 2, a(Action::VileChase), S_VILE_RUN10), // S_VILE_RUN9
    s(SPR_VILE, 4, 2, a(Action::VileChase), S_VILE_RUN11), // S_VILE_RUN10
    s(SPR_VILE, 5, 2, a(Action::VileChase), S_VILE_RUN12), // S_VILE_RUN11
    s(SPR_VILE, 5, 2, a(Action::VileChase), S_VILE_RUN1), // S_VILE_RUN12
    s(SPR_VILE, 32774, 0, a(Action::VileStart), S_VILE_ATK2), // S_VILE_ATK1
    s(SPR_VILE, 32774, 10, a(Action::FaceTarget), S_VILE_ATK3), // S_VILE_ATK2
    s(SPR_VILE, 32775, 8, a(Action::VileTarget), S_VILE_ATK4), // S_VILE_ATK3
    s(SPR_VILE, 32776, 8, a(Action::FaceTarget), S_VILE_ATK5), // S_VILE_ATK4
    s(SPR_VILE, 32777, 8, a(Action::FaceTarget), S_VILE_ATK6), // S_VILE_ATK5
    s(SPR_VILE, 32778, 8, a(Action::FaceTarget), S_VILE_ATK7), // S_VILE_ATK6
    s(SPR_VILE, 32779, 8, a(Action::FaceTarget), S_VILE_ATK8), // S_VILE_ATK7
    s(SPR_VILE, 32780, 8, a(Action::FaceTarget), S_VILE_ATK9), // S_VILE_ATK8
    s(SPR_VILE, 32781, 8, a(Action::FaceTarget), S_VILE_ATK10), // S_VILE_ATK9
    s(SPR_VILE, 32782, 8, a(Action::VileAttack), S_VILE_ATK11), // S_VILE_ATK10
    s(SPR_VILE, 32783, 20, None, S_VILE_RUN1), // S_VILE_ATK11
    s(SPR_VILE, 32794, 10, None, S_VILE_HEAL2), // S_VILE_HEAL1
    s(SPR_VILE, 32795, 10, None, S_VILE_HEAL3), // S_VILE_HEAL2
    s(SPR_VILE, 32796, 10, None, S_VILE_RUN1), // S_VILE_HEAL3
    s(SPR_VILE, 16, 5, None, S_VILE_PAIN2), // S_VILE_PAIN
    s(SPR_VILE, 16, 5, a(Action::Pain), S_VILE_RUN1), // S_VILE_PAIN2
    s(SPR_VILE, 16, 7, None, S_VILE_DIE2), // S_VILE_DIE1
    s(SPR_VILE, 17, 7, a(Action::Scream), S_VILE_DIE3), // S_VILE_DIE2
    s(SPR_VILE, 18, 7, a(Action::Fall), S_VILE_DIE4), // S_VILE_DIE3
    s(SPR_VILE, 19, 7, None, S_VILE_DIE5), // S_VILE_DIE4
    s(SPR_VILE, 20, 7, None, S_VILE_DIE6), // S_VILE_DIE5
    s(SPR_VILE, 21, 7, None, S_VILE_DIE7), // S_VILE_DIE6
    s(SPR_VILE, 22, 7, None, S_VILE_DIE8), // S_VILE_DIE7
    s(SPR_VILE, 23, 5, None, S_VILE_DIE9), // S_VILE_DIE8
    s(SPR_VILE, 24, 5, None, S_VILE_DIE10), // S_VILE_DIE9
    s(SPR_VILE, 25, -1, None, S_NULL), // S_VILE_DIE10
    s(SPR_FIRE, 32768, 2, a(Action::StartFire), S_FIRE2), // S_FIRE1
    s(SPR_FIRE, 32769, 2, a(Action::Fire), S_FIRE3), // S_FIRE2
    s(SPR_FIRE, 32768, 2, a(Action::Fire), S_FIRE4), // S_FIRE3
    s(SPR_FIRE, 32769, 2, a(Action::Fire), S_FIRE5), // S_FIRE4
    s(SPR_FIRE, 32770, 2, a(Action::FireCrackle), S_FIRE6), // S_FIRE5
    s(SPR_FIRE, 32769, 2, a(Action::Fire), S_FIRE7), // S_FIRE6
    s(SPR_FIRE, 32770, 2, a(Action::Fire), S_FIRE8), // S_FIRE7
    s(SPR_FIRE, 32769, 2, a(Action::Fire), S_FIRE9), // S_FIRE8
    s(SPR_FIRE, 32770, 2, a(Action::Fire), S_FIRE10), // S_FIRE9
    s(SPR_FIRE, 32771, 2, a(Action::Fire), S_FIRE11), // S_FIRE10
    s(SPR_FIRE, 32770, 2, a(Action::Fire), S_FIRE12), // S_FIRE11
    s(SPR_FIRE, 32771, 2, a(Action::Fire), S_FIRE13), // S_FIRE12
    s(SPR_FIRE, 32770, 2, a(Action::Fire), S_FIRE14), // S_FIRE13
    s(SPR_FIRE, 32771, 2, a(Action::Fire), S_FIRE15), // S_FIRE14
    s(SPR_FIRE, 32772, 2, a(Action::Fire), S_FIRE16), // S_FIRE15
    s(SPR_FIRE, 32771, 2, a(Action::Fire), S_FIRE17), // S_FIRE16
    s(SPR_FIRE, 32772, 2, a(Action::Fire), S_FIRE18), // S_FIRE17
    s(SPR_FIRE, 32771, 2, a(Action::Fire), S_FIRE19), // S_FIRE18
    s(SPR_FIRE, 32772, 2, a(Action::FireCrackle), S_FIRE20), // S_FIRE19
    s(SPR_FIRE, 32773, 2, a(Action::Fire), S_FIRE21), // S_FIRE20
    s(SPR_FIRE, 32772, 2, a(Action::Fire), S_FIRE22), // S_FIRE21
    s(SPR_FIRE, 32773, 2, a(Action::Fire), S_FIRE23), // S_FIRE22
    s(SPR_FIRE, 32772, 2, a(Action::Fire), S_FIRE24), // S_FIRE23
    s(SPR_FIRE, 32773, 2, a(Action::Fire), S_FIRE25), // S_FIRE24
    s(SPR_FIRE, 32774, 2, a(Action::Fire), S_FIRE26), // S_FIRE25
    s(SPR_FIRE, 32775, 2, a(Action::Fire), S_FIRE27), // S_FIRE26
    s(SPR_FIRE, 32774, 2, a(Action::Fire), S_FIRE28), // S_FIRE27
    s(SPR_FIRE, 32775, 2, a(Action::Fire), S_FIRE29), // S_FIRE28
    s(SPR_FIRE, 32774, 2, a(Action::Fire), S_FIRE30), // S_FIRE29
    s(SPR_FIRE, 32775, 2, a(Action::Fire), S_NULL), // S_FIRE30
    s(SPR_PUFF, 1, 4, None, S_SMOKE2), // S_SMOKE1
    s(SPR_PUFF, 2, 4, None, S_SMOKE3), // S_SMOKE2
    s(SPR_PUFF, 1, 4, None, S_SMOKE4), // S_SMOKE3
    s(SPR_PUFF, 2, 4, None, S_SMOKE5), // S_SMOKE4
    s(SPR_PUFF, 3, 4, None, S_NULL), // S_SMOKE5
    s(SPR_FATB, 32768, 2, a(Action::Tracer), S_TRACER2), // S_TRACER
    s(SPR_FATB, 32769, 2, a(Action::Tracer), S_TRACER), // S_TRACER2
    s(SPR_FBXP, 32768, 8, None, S_TRACEEXP2), // S_TRACEEXP1
    s(SPR_FBXP, 32769, 6, None, S_TRACEEXP3), // S_TRACEEXP2
    s(SPR_FBXP, 32770, 4, None, S_NULL), // S_TRACEEXP3
    s(SPR_SKEL, 0, 10, a(Action::Look), S_SKEL_STND2), // S_SKEL_STND
    s(SPR_SKEL, 1, 10, a(Action::Look), S_SKEL_STND), // S_SKEL_STND2
    s(SPR_SKEL, 0, 2, a(Action::Chase), S_SKEL_RUN2), // S_SKEL_RUN1
    s(SPR_SKEL, 0, 2, a(Action::Chase), S_SKEL_RUN3), // S_SKEL_RUN2
    s(SPR_SKEL, 1, 2, a(Action::Chase), S_SKEL_RUN4), // S_SKEL_RUN3
    s(SPR_SKEL, 1, 2, a(Action::Chase), S_SKEL_RUN5), // S_SKEL_RUN4
    s(SPR_SKEL, 2, 2, a(Action::Chase), S_SKEL_RUN6), // S_SKEL_RUN5
    s(SPR_SKEL, 2, 2, a(Action::Chase), S_SKEL_RUN7), // S_SKEL_RUN6
    s(SPR_SKEL, 3, 2, a(Action::Chase), S_SKEL_RUN8), // S_SKEL_RUN7
    s(SPR_SKEL, 3, 2, a(Action::Chase), S_SKEL_RUN9), // S_SKEL_RUN8
    s(SPR_SKEL, 4, 2, a(Action::Chase), S_SKEL_RUN10), // S_SKEL_RUN9
    s(SPR_SKEL, 4, 2, a(Action::Chase), S_SKEL_RUN11), // S_SKEL_RUN10
    s(SPR_SKEL, 5, 2, a(Action::Chase), S_SKEL_RUN12), // S_SKEL_RUN11
    s(SPR_SKEL, 5, 2, a(Action::Chase), S_SKEL_RUN1), // S_SKEL_RUN12
    s(SPR_SKEL, 6, 0, a(Action::FaceTarget), S_SKEL_FIST2), // S_SKEL_FIST1
    s(SPR_SKEL, 6, 6, a(Action::SkelWhoosh), S_SKEL_FIST3), // S_SKEL_FIST2
    s(SPR_SKEL, 7, 6, a(Action::FaceTarget), S_SKEL_FIST4), // S_SKEL_FIST3
    s(SPR_SKEL, 8, 6, a(Action::SkelFist), S_SKEL_RUN1), // S_SKEL_FIST4
    s(SPR_SKEL, 32777, 0, a(Action::FaceTarget), S_SKEL_MISS2), // S_SKEL_MISS1
    s(SPR_SKEL, 32777, 10, a(Action::FaceTarget), S_SKEL_MISS3), // S_SKEL_MISS2
    s(SPR_SKEL, 10, 10, a(Action::SkelMissile), S_SKEL_MISS4), // S_SKEL_MISS3
    s(SPR_SKEL, 10, 10, a(Action::FaceTarget), S_SKEL_RUN1), // S_SKEL_MISS4
    s(SPR_SKEL, 11, 5, None, S_SKEL_PAIN2), // S_SKEL_PAIN
    s(SPR_SKEL, 11, 5, a(Action::Pain), S_SKEL_RUN1), // S_SKEL_PAIN2
    s(SPR_SKEL, 11, 7, None, S_SKEL_DIE2), // S_SKEL_DIE1
    s(SPR_SKEL, 12, 7, None, S_SKEL_DIE3), // S_SKEL_DIE2
    s(SPR_SKEL, 13, 7, a(Action::Scream), S_SKEL_DIE4), // S_SKEL_DIE3
    s(SPR_SKEL, 14, 7, a(Action::Fall), S_SKEL_DIE5), // S_SKEL_DIE4
    s(SPR_SKEL, 15, 7, None, S_SKEL_DIE6), // S_SKEL_DIE5
    s(SPR_SKEL, 16, -1, None, S_NULL), // S_SKEL_DIE6
    s(SPR_SKEL, 16, 5, None, S_SKEL_RAISE2), // S_SKEL_RAISE1
    s(SPR_SKEL, 15, 5, None, S_SKEL_RAISE3), // S_SKEL_RAISE2
    s(SPR_SKEL, 14, 5, None, S_SKEL_RAISE4), // S_SKEL_RAISE3
    s(SPR_SKEL, 13, 5, None, S_SKEL_RAISE5), // S_SKEL_RAISE4
    s(SPR_SKEL, 12, 5, None, S_SKEL_RAISE6), // S_SKEL_RAISE5
    s(SPR_SKEL, 11, 5, None, S_SKEL_RUN1), // S_SKEL_RAISE6
    s(SPR_MANF, 32768, 4, None, S_FATSHOT2), // S_FATSHOT1
    s(SPR_MANF, 32769, 4, None, S_FATSHOT1), // S_FATSHOT2
    s(SPR_MISL, 32769, 8, None, S_FATSHOTX2), // S_FATSHOTX1
    s(SPR_MISL, 32770, 6, None, S_FATSHOTX3), // S_FATSHOTX2
    s(SPR_MISL, 32771, 4, None, S_NULL), // S_FATSHOTX3
    s(SPR_FATT, 0, 15, a(Action::Look), S_FATT_STND2), // S_FATT_STND
    s(SPR_FATT, 1, 15, a(Action::Look), S_FATT_STND), // S_FATT_STND2
    s(SPR_FATT, 0, 4, a(Action::Chase), S_FATT_RUN2), // S_FATT_RUN1
    s(SPR_FATT, 0, 4, a(Action::Chase), S_FATT_RUN3), // S_FATT_RUN2
    s(SPR_FATT, 1, 4, a(Action::Chase), S_FATT_RUN4), // S_FATT_RUN3
    s(SPR_FATT, 1, 4, a(Action::Chase), S_FATT_RUN5), // S_FATT_RUN4
    s(SPR_FATT, 2, 4, a(Action::Chase), S_FATT_RUN6), // S_FATT_RUN5
    s(SPR_FATT, 2, 4, a(Action::Chase), S_FATT_RUN7), // S_FATT_RUN6
    s(SPR_FATT, 3, 4, a(Action::Chase), S_FATT_RUN8), // S_FATT_RUN7
    s(SPR_FATT, 3, 4, a(Action::Chase), S_FATT_RUN9), // S_FATT_RUN8
    s(SPR_FATT, 4, 4, a(Action::Chase), S_FATT_RUN10), // S_FATT_RUN9
    s(SPR_FATT, 4, 4, a(Action::Chase), S_FATT_RUN11), // S_FATT_RUN10
    s(SPR_FATT, 5, 4, a(Action::Chase), S_FATT_RUN12), // S_FATT_RUN11
    s(SPR_FATT, 5, 4, a(Action::Chase), S_FATT_RUN1), // S_FATT_RUN12
    s(SPR_FATT, 6, 20, a(Action::FatRaise), S_FATT_ATK2), // S_FATT_ATK1
    s(SPR_FATT, 32775, 10, a(Action::FatAttack1), S_FATT_ATK3), // S_FATT_ATK2
    s(SPR_FATT, 8, 5, a(Action::FaceTarget), S_FATT_ATK4), // S_FATT_ATK3
    s(SPR_FATT, 6, 5, a(Action::FaceTarget), S_FATT_ATK5), // S_FATT_ATK4
    s(SPR_FATT, 32775, 10, a(Action::FatAttack2), S_FATT_ATK6), // S_FATT_ATK5
    s(SPR_FATT, 8, 5, a(Action::FaceTarget), S_FATT_ATK7), // S_FATT_ATK6
    s(SPR_FATT, 6, 5, a(Action::FaceTarget), S_FATT_ATK8), // S_FATT_ATK7
    s(SPR_FATT, 32775, 10, a(Action::FatAttack3), S_FATT_ATK9), // S_FATT_ATK8
    s(SPR_FATT, 8, 5, a(Action::FaceTarget), S_FATT_ATK10), // S_FATT_ATK9
    s(SPR_FATT, 6, 5, a(Action::FaceTarget), S_FATT_RUN1), // S_FATT_ATK10
    s(SPR_FATT, 9, 3, None, S_FATT_PAIN2), // S_FATT_PAIN
    s(SPR_FATT, 9, 3, a(Action::Pain), S_FATT_RUN1), // S_FATT_PAIN2
    s(SPR_FATT, 10, 6, None, S_FATT_DIE2), // S_FATT_DIE1
    s(SPR_FATT, 11, 6, a(Action::Scream), S_FATT_DIE3), // S_FATT_DIE2
    s(SPR_FATT, 12, 6, a(Action::Fall), S_FATT_DIE4), // S_FATT_DIE3
    s(SPR_FATT, 13, 6, None, S_FATT_DIE5), // S_FATT_DIE4
    s(SPR_FATT, 14, 6, None, S_FATT_DIE6), // S_FATT_DIE5
    s(SPR_FATT, 15, 6, None, S_FATT_DIE7), // S_FATT_DIE6
    s(SPR_FATT, 16, 6, None, S_FATT_DIE8), // S_FATT_DIE7
    s(SPR_FATT, 17, 6, None, S_FATT_DIE9), // S_FATT_DIE8
    s(SPR_FATT, 18, 6, None, S_FATT_DIE10), // S_FATT_DIE9
    s(SPR_FATT, 19, -1, a(Action::BossDeath), S_NULL), // S_FATT_DIE10
    s(SPR_FATT, 17, 5, None, S_FATT_RAISE2), // S_FATT_RAISE1
    s(SPR_FATT, 16, 5, None, S_FATT_RAISE3), // S_FATT_RAISE2
    s(SPR_FATT, 15, 5, None, S_FATT_RAISE4), // S_FATT_RAISE3
    s(SPR_FATT, 14, 5, None, S_FATT_RAISE5), // S_FATT_RAISE4
    s(SPR_FATT, 13, 5, None, S_FATT_RAISE6), // S_FATT_RAISE5
    s(SPR_FATT, 12, 5, None, S_FATT_RAISE7), // S_FATT_RAISE6
    s(SPR_FATT, 11, 5, None, S_FATT_RAISE8), // S_FATT_RAISE7
    s(SPR_FATT, 10, 5, None, S_FATT_RUN1), // S_FATT_RAISE8
    s(SPR_CPOS, 0, 10, a(Action::Look), S_CPOS_STND2), // S_CPOS_STND
    s(SPR_CPOS, 1, 10, a(Action::Look), S_CPOS_STND), // S_CPOS_STND2
    s(SPR_CPOS, 0, 3, a(Action::Chase), S_CPOS_RUN2), // S_CPOS_RUN1
    s(SPR_CPOS, 0, 3, a(Action::Chase), S_CPOS_RUN3), // S_CPOS_RUN2
    s(SPR_CPOS, 1, 3, a(Action::Chase), S_CPOS_RUN4), // S_CPOS_RUN3
    s(SPR_CPOS, 1, 3, a(Action::Chase), S_CPOS_RUN5), // S_CPOS_RUN4
    s(SPR_CPOS, 2, 3, a(Action::Chase), S_CPOS_RUN6), // S_CPOS_RUN5
    s(SPR_CPOS, 2, 3, a(Action::Chase), S_CPOS_RUN7), // S_CPOS_RUN6
    s(SPR_CPOS, 3, 3, a(Action::Chase), S_CPOS_RUN8), // S_CPOS_RUN7
    s(SPR_CPOS, 3, 3, a(Action::Chase), S_CPOS_RUN1), // S_CPOS_RUN8
    s(SPR_CPOS, 4, 10, a(Action::FaceTarget), S_CPOS_ATK2), // S_CPOS_ATK1
    s(SPR_CPOS, 32773, 4, a(Action::CPosAttack), S_CPOS_ATK3), // S_CPOS_ATK2
    s(SPR_CPOS, 32772, 4, a(Action::CPosAttack), S_CPOS_ATK4), // S_CPOS_ATK3
    s(SPR_CPOS, 5, 1, a(Action::CPosRefire), S_CPOS_ATK2), // S_CPOS_ATK4
    s(SPR_CPOS, 6, 3, None, S_CPOS_PAIN2), // S_CPOS_PAIN
    s(SPR_CPOS, 6, 3, a(Action::Pain), S_CPOS_RUN1), // S_CPOS_PAIN2
    s(SPR_CPOS, 7, 5, None, S_CPOS_DIE2), // S_CPOS_DIE1
    s(SPR_CPOS, 8, 5, a(Action::Scream), S_CPOS_DIE3), // S_CPOS_DIE2
    s(SPR_CPOS, 9, 5, a(Action::Fall), S_CPOS_DIE4), // S_CPOS_DIE3
    s(SPR_CPOS, 10, 5, None, S_CPOS_DIE5), // S_CPOS_DIE4
    s(SPR_CPOS, 11, 5, None, S_CPOS_DIE6), // S_CPOS_DIE5
    s(SPR_CPOS, 12, 5, None, S_CPOS_DIE7), // S_CPOS_DIE6
    s(SPR_CPOS, 13, -1, None, S_NULL), // S_CPOS_DIE7
    s(SPR_CPOS, 14, 5, None, S_CPOS_XDIE2), // S_CPOS_XDIE1
    s(SPR_CPOS, 15, 5, a(Action::XScream), S_CPOS_XDIE3), // S_CPOS_XDIE2
    s(SPR_CPOS, 16, 5, a(Action::Fall), S_CPOS_XDIE4), // S_CPOS_XDIE3
    s(SPR_CPOS, 17, 5, None, S_CPOS_XDIE5), // S_CPOS_XDIE4
    s(SPR_CPOS, 18, 5, None, S_CPOS_XDIE6), // S_CPOS_XDIE5
    s(SPR_CPOS, 19, -1, None, S_NULL), // S_CPOS_XDIE6
    s(SPR_CPOS, 13, 5, None, S_CPOS_RAISE2), // S_CPOS_RAISE1
    s(SPR_CPOS, 12, 5, None, S_CPOS_RAISE3), // S_CPOS_RAISE2
    s(SPR_CPOS, 11, 5, None, S_CPOS_RAISE4), // S_CPOS_RAISE3
    s(SPR_CPOS, 10, 5, None, S_CPOS_RAISE5), // S_CPOS_RAISE4
    s(SPR_CPOS, 9, 5, None, S_CPOS_RAISE6), // S_CPOS_RAISE5
    s(SPR_CPOS, 8, 5, None, S_CPOS_RAISE7), // S_CPOS_RAISE6
    s(SPR_CPOS, 7, 5, None, S_CPOS_RUN1), // S_CPOS_RAISE7
    s(SPR_TROO, 0, 10, a(Action::Look), S_TROO_STND2), // S_TROO_STND
    s(SPR_TROO, 1, 10, a(Action::Look), S_TROO_STND), // S_TROO_STND2
    s(SPR_TROO, 0, 3, a(Action::Chase), S_TROO_RUN2), // S_TROO_RUN1
    s(SPR_TROO, 0, 3, a(Action::Chase), S_TROO_RUN3), // S_TROO_RUN2
    s(SPR_TROO, 1, 3, a(Action::Chase), S_TROO_RUN4), // S_TROO_RUN3
    s(SPR_TROO, 1, 3, a(Action::Chase), S_TROO_RUN5), // S_TROO_RUN4
    s(SPR_TROO, 2, 3, a(Action::Chase), S_TROO_RUN6), // S_TROO_RUN5
    s(SPR_TROO, 2, 3, a(Action::Chase), S_TROO_RUN7), // S_TROO_RUN6
    s(SPR_TROO, 3, 3, a(Action::Chase), S_TROO_RUN8), // S_TROO_RUN7
    s(SPR_TROO, 3, 3, a(Action::Chase), S_TROO_RUN1), // S_TROO_RUN8
    s(SPR_TROO, 4, 8, a(Action::FaceTarget), S_TROO_ATK2), // S_TROO_ATK1
    s(SPR_TROO, 5, 8, a(Action::FaceTarget), S_TROO_ATK3), // S_TROO_ATK2
    s(SPR_TROO, 6, 6, a(Action::TroopAttack), S_TROO_RUN1), // S_TROO_ATK3
    s(SPR_TROO, 7, 2, None, S_TROO_PAIN2), // S_TROO_PAIN
    s(SPR_TROO, 7, 2, a(Action::Pain), S_TROO_RUN1), // S_TROO_PAIN2
    s(SPR_TROO, 8, 8, None, S_TROO_DIE2), // S_TROO_DIE1
    s(SPR_TROO, 9, 8, a(Action::Scream), S_TROO_DIE3), // S_TROO_DIE2
    s(SPR_TROO, 10, 6, None, S_TROO_DIE4), // S_TROO_DIE3
    s(SPR_TROO, 11, 6, a(Action::Fall), S_TROO_DIE5), // S_TROO_DIE4
    s(SPR_TROO, 12, -1, None, S_NULL), // S_TROO_DIE5
    s(SPR_TROO, 13, 5, None, S_TROO_XDIE2), // S_TROO_XDIE1
    s(SPR_TROO, 14, 5, a(Action::XScream), S_TROO_XDIE3), // S_TROO_XDIE2
    s(SPR_TROO, 15, 5, None, S_TROO_XDIE4), // S_TROO_XDIE3
    s(SPR_TROO, 16, 5, a(Action::Fall), S_TROO_XDIE5), // S_TROO_XDIE4
    s(SPR_TROO, 17, 5, None, S_TROO_XDIE6), // S_TROO_XDIE5
    s(SPR_TROO, 18, 5, None, S_TROO_XDIE7), // S_TROO_XDIE6
    s(SPR_TROO, 19, 5, None, S_TROO_XDIE8), // S_TROO_XDIE7
    s(SPR_TROO, 20, -1, None, S_NULL), // S_TROO_XDIE8
    s(SPR_TROO, 12, 8, None, S_TROO_RAISE2), // S_TROO_RAISE1
    s(SPR_TROO, 11, 8, None, S_TROO_RAISE3), // S_TROO_RAISE2
    s(SPR_TROO, 10, 6, None, S_TROO_RAISE4), // S_TROO_RAISE3
    s(SPR_TROO, 9, 6, None, S_TROO_RAISE5), // S_TROO_RAISE4
    s(SPR_TROO, 8, 6, None, S_TROO_RUN1), // S_TROO_RAISE5
    s(SPR_SARG, 0, 10, a(Action::Look), S_SARG_STND2), // S_SARG_STND
    s(SPR_SARG, 1, 10, a(Action::Look), S_SARG_STND), // S_SARG_STND2
    s(SPR_SARG, 0, 2, a(Action::Chase), S_SARG_RUN2), // S_SARG_RUN1
    s(SPR_SARG, 0, 2, a(Action::Chase), S_SARG_RUN3), // S_SARG_RUN2
    s(SPR_SARG, 1, 2, a(Action::Chase), S_SARG_RUN4), // S_SARG_RUN3
    s(SPR_SARG, 1, 2, a(Action::Chase), S_SARG_RUN5), // S_SARG_RUN4
    s(SPR_SARG, 2, 2, a(Action::Chase), S_SARG_RUN6), // S_SARG_RUN5
    s(SPR_SARG, 2, 2, a(Action::Chase), S_SARG_RUN7), // S_SARG_RUN6
    s(SPR_SARG, 3, 2, a(Action::Chase), S_SARG_RUN8), // S_SARG_RUN7
    s(SPR_SARG, 3, 2, a(Action::Chase), S_SARG_RUN1), // S_SARG_RUN8
    s(SPR_SARG, 4, 8, a(Action::FaceTarget), S_SARG_ATK2), // S_SARG_ATK1
    s(SPR_SARG, 5, 8, a(Action::FaceTarget), S_SARG_ATK3), // S_SARG_ATK2
    s(SPR_SARG, 6, 8, a(Action::SargAttack), S_SARG_RUN1), // S_SARG_ATK3
    s(SPR_SARG, 7, 2, None, S_SARG_PAIN2), // S_SARG_PAIN
    s(SPR_SARG, 7, 2, a(Action::Pain), S_SARG_RUN1), // S_SARG_PAIN2
    s(SPR_SARG, 8, 8, None, S_SARG_DIE2), // S_SARG_DIE1
    s(SPR_SARG, 9, 8, a(Action::Scream), S_SARG_DIE3), // S_SARG_DIE2
    s(SPR_SARG, 10, 4, None, S_SARG_DIE4), // S_SARG_DIE3
    s(SPR_SARG, 11, 4, a(Action::Fall), S_SARG_DIE5), // S_SARG_DIE4
    s(SPR_SARG, 12, 4, None, S_SARG_DIE6), // S_SARG_DIE5
    s(SPR_SARG, 13, -1, None, S_NULL), // S_SARG_DIE6
    s(SPR_SARG, 13, 5, None, S_SARG_RAISE2), // S_SARG_RAISE1
    s(SPR_SARG, 12, 5, None, S_SARG_RAISE3), // S_SARG_RAISE2
    s(SPR_SARG, 11, 5, None, S_SARG_RAISE4), // S_SARG_RAISE3
    s(SPR_SARG, 10, 5, None, S_SARG_RAISE5), // S_SARG_RAISE4
    s(SPR_SARG, 9, 5, None, S_SARG_RAISE6), // S_SARG_RAISE5
    s(SPR_SARG, 8, 5, None, S_SARG_RUN1), // S_SARG_RAISE6
    s(SPR_HEAD, 0, 10, a(Action::Look), S_HEAD_STND), // S_HEAD_STND
    s(SPR_HEAD, 0, 3, a(Action::Chase), S_HEAD_RUN1), // S_HEAD_RUN1
    s(SPR_HEAD, 1, 5, a(Action::FaceTarget), S_HEAD_ATK2), // S_HEAD_ATK1
    s(SPR_HEAD, 2, 5, a(Action::FaceTarget), S_HEAD_ATK3), // S_HEAD_ATK2
    s(SPR_HEAD, 32771, 5, a(Action::HeadAttack), S_HEAD_RUN1), // S_HEAD_ATK3
    s(SPR_HEAD, 4, 3, None, S_HEAD_PAIN2), // S_HEAD_PAIN
    s(SPR_HEAD, 4, 3, a(Action::Pain), S_HEAD_PAIN3), // S_HEAD_PAIN2
    s(SPR_HEAD, 5, 6, None, S_HEAD_RUN1), // S_HEAD_PAIN3
    s(SPR_HEAD, 6, 8, None, S_HEAD_DIE2), // S_HEAD_DIE1
    s(SPR_HEAD, 7, 8, a(Action::Scream), S_HEAD_DIE3), // S_HEAD_DIE2
    s(SPR_HEAD, 8, 8, None, S_HEAD_DIE4), // S_HEAD_DIE3
    s(SPR_HEAD, 9, 8, None, S_HEAD_DIE5), // S_HEAD_DIE4
    s(SPR_HEAD, 10, 8, a(Action::Fall), S_HEAD_DIE6), // S_HEAD_DIE5
    s(SPR_HEAD, 11, -1, None, S_NULL), // S_HEAD_DIE6
    s(SPR_HEAD, 11, 8, None, S_HEAD_RAISE2), // S_HEAD_RAISE1
    s(SPR_HEAD, 10, 8, None, S_HEAD_RAISE3), // S_HEAD_RAISE2
    s(SPR_HEAD, 9, 8, None, S_HEAD_RAISE4), // S_HEAD_RAISE3
    s(SPR_HEAD, 8, 8, None, S_HEAD_RAISE5), // S_HEAD_RAISE4
    s(SPR_HEAD, 7, 8, None, S_HEAD_RAISE6), // S_HEAD_RAISE5
    s(SPR_HEAD, 6, 8, None, S_HEAD_RUN1), // S_HEAD_RAISE6
    s(SPR_BAL7, 32768, 4, None, S_BRBALL2), // S_BRBALL1
    s(SPR_BAL7, 32769, 4, None, S_BRBALL1), // S_BRBALL2
    s(SPR_BAL7, 32770, 6, None, S_BRBALLX2), // S_BRBALLX1
    s(SPR_BAL7, 32771, 6, None, S_BRBALLX3), // S_BRBALLX2
    s(SPR_BAL7, 32772, 6, None, S_NULL), // S_BRBALLX3
    s(SPR_BOSS, 0, 10, a(Action::Look), S_BOSS_STND2), // S_BOSS_STND
    s(SPR_BOSS, 1, 10, a(Action::Look), S_BOSS_STND), // S_BOSS_STND2
    s(SPR_BOSS, 0, 3, a(Action::Chase), S_BOSS_RUN2), // S_BOSS_RUN1
    s(SPR_BOSS, 0, 3, a(Action::Chase), S_BOSS_RUN3), // S_BOSS_RUN2
    s(SPR_BOSS, 1, 3, a(Action::Chase), S_BOSS_RUN4), // S_BOSS_RUN3
    s(SPR_BOSS, 1, 3, a(Action::Chase), S_BOSS_RUN5), // S_BOSS_RUN4
    s(SPR_BOSS, 2, 3, a(Action::Chase), S_BOSS_RUN6), // S_BOSS_RUN5
    s(SPR_BOSS, 2, 3, a(Action::Chase), S_BOSS_RUN7), // S_BOSS_RUN6
    s(SPR_BOSS, 3, 3, a(Action::Chase), S_BOSS_RUN8), // S_BOSS_RUN7
    s(SPR_BOSS, 3, 3, a(Action::Chase), S_BOSS_RUN1), // S_BOSS_RUN8
    s(SPR_BOSS, 4, 8, a(Action::FaceTarget), S_BOSS_ATK2), // S_BOSS_ATK1
    s(SPR_BOSS, 5, 8, a(Action::FaceTarget), S_BOSS_ATK3), // S_BOSS_ATK2
    s(SPR_BOSS, 6, 8, a(Action::BruisAttack), S_BOSS_RUN1), // S_BOSS_ATK3
    s(SPR_BOSS, 7, 2, None, S_BOSS_PAIN2), // S_BOSS_PAIN
    s(SPR_BOSS, 7, 2, a(Action::Pain), S_BOSS_RUN1), // S_BOSS_PAIN2
    s(SPR_BOSS, 8, 8, None, S_BOSS_DIE2), // S_BOSS_DIE1
    s(SPR_BOSS, 9, 8, a(Action::Scream), S_BOSS_DIE3), // S_BOSS_DIE2
    s(SPR_BOSS, 10, 8, None, S_BOSS_DIE4), // S_BOSS_DIE3
    s(SPR_BOSS, 11, 8, a(Action::Fall), S_BOSS_DIE5), // S_BOSS_DIE4
    s(SPR_BOSS, 12, 8, None, S_BOSS_DIE6), // S_BOSS_DIE5
    s(SPR_BOSS, 13, 8, None, S_BOSS_DIE7), // S_BOSS_DIE6
    s(SPR_BOSS, 14, -1, a(Action::BossDeath), S_NULL), // S_BOSS_DIE7
    s(SPR_BOSS, 14, 8, None, S_BOSS_RAISE2), // S_BOSS_RAISE1
    s(SPR_BOSS, 13, 8, None, S_BOSS_RAISE3), // S_BOSS_RAISE2
    s(SPR_BOSS, 12, 8, None, S_BOSS_RAISE4), // S_BOSS_RAISE3
    s(SPR_BOSS, 11, 8, None, S_BOSS_RAISE5), // S_BOSS_RAISE4
    s(SPR_BOSS, 10, 8, None, S_BOSS_RAISE6), // S_BOSS_RAISE5
    s(SPR_BOSS, 9, 8, None, S_BOSS_RAISE7), // S_BOSS_RAISE6
    s(SPR_BOSS, 8, 8, None, S_BOSS_RUN1), // S_BOSS_RAISE7
    s(SPR_BOS2, 0, 10, a(Action::Look), S_BOS2_STND2), // S_BOS2_STND
    s(SPR_BOS2, 1, 10, a(Action::Look), S_BOS2_STND), // S_BOS2_STND2
    s(SPR_BOS2, 0, 3, a(Action::Chase), S_BOS2_RUN2), // S_BOS2_RUN1
    s(SPR_BOS2, 0, 3, a(Action::Chase), S_BOS2_RUN3), // S_BOS2_RUN2
    s(SPR_BOS2, 1, 3, a(Action::Chase), S_BOS2_RUN4), // S_BOS2_RUN3
    s(SPR_BOS2, 1, 3, a(Action::Chase), S_BOS2_RUN5), // S_BOS2_RUN4
    s(SPR_BOS2, 2, 3, a(Action::Chase), S_BOS2_RUN6), // S_BOS2_RUN5
    s(SPR_BOS2, 2, 3, a(Action::Chase), S_BOS2_RUN7), // S_BOS2_RUN6
    s(SPR_BOS2, 3, 3, a(Action::Chase), S_BOS2_RUN8), // S_BOS2_RUN7
    s(SPR_BOS2, 3, 3, a(Action::Chase), S_BOS2_RUN1), // S_BOS2_RUN8
    s(SPR_BOS2, 4, 8, a(Action::FaceTarget), S_BOS2_ATK2), // S_BOS2_ATK1
    s(SPR_BOS2, 5, 8, a(Action::FaceTarget), S_BOS2_ATK3), // S_BOS2_ATK2
    s(SPR_BOS2, 6, 8, a(Action::BruisAttack), S_BOS2_RUN1), // S_BOS2_ATK3
    s(SPR_BOS2, 7, 2, None, S_BOS2_PAIN2), // S_BOS2_PAIN
    s(SPR_BOS2, 7, 2, a(Action::Pain), S_BOS2_RUN1), // S_BOS2_PAIN2
    s(SPR_BOS2, 8, 8, None, S_BOS2_DIE2), // S_BOS2_DIE1
    s(SPR_BOS2, 9, 8, a(Action::Scream), S_BOS2_DIE3), // S_BOS2_DIE2
    s(SPR_BOS2, 10, 8, None, S_BOS2_DIE4), // S_BOS2_DIE3
    s(SPR_BOS2, 11, 8, a(Action::Fall), S_BOS2_DIE5), // S_BOS2_DIE4
    s(SPR_BOS2, 12, 8, None, S_BOS2_DIE6), // S_BOS2_DIE5
    s(SPR_BOS2, 13, 8, None, S_BOS2_DIE7), // S_BOS2_DIE6
    s(SPR_BOS2, 14, -1, None, S_NULL), // S_BOS2_DIE7
    s(SPR_BOS2, 14, 8, None, S_BOS2_RAISE2), // S_BOS2_RAISE1
    s(SPR_BOS2, 13, 8, None, S_BOS2_RAISE3), // S_BOS2_RAISE2
    s(SPR_BOS2, 12, 8, None, S_BOS2_RAISE4), // S_BOS2_RAISE3
    s(SPR_BOS2, 11, 8, None, S_BOS2_RAISE5), // S_BOS2_RAISE4
    s(SPR_BOS2, 10, 8, None, S_BOS2_RAISE6), // S_BOS2_RAISE5
    s(SPR_BOS2, 9, 8, None, S_BOS2_RAISE7), // S_BOS2_RAISE6
    s(SPR_BOS2, 8, 8, None, S_BOS2_RUN1), // S_BOS2_RAISE7
    s(SPR_SKUL, 32768, 10, a(Action::Look), S_SKULL_STND2), // S_SKULL_STND
    s(SPR_SKUL, 32769, 10, a(Action::Look), S_SKULL_STND), // S_SKULL_STND2
    s(SPR_SKUL, 32768, 6, a(Action::Chase), S_SKULL_RUN2), // S_SKULL_RUN1
    s(SPR_SKUL, 32769, 6, a(Action::Chase), S_SKULL_RUN1), // S_SKULL_RUN2
    s(SPR_SKUL, 32770, 10, a(Action::FaceTarget), S_SKULL_ATK2), // S_SKULL_ATK1
    s(SPR_SKUL, 32771, 4, a(Action::SkullAttack), S_SKULL_ATK3), // S_SKULL_ATK2
    s(SPR_SKUL, 32770, 4, None, S_SKULL_ATK4), // S_SKULL_ATK3
    s(SPR_SKUL, 32771, 4, None, S_SKULL_ATK3), // S_SKULL_ATK4
    s(SPR_SKUL, 32772, 3, None, S_SKULL_PAIN2), // S_SKULL_PAIN
    s(SPR_SKUL, 32772, 3, a(Action::Pain), S_SKULL_RUN1), // S_SKULL_PAIN2
    s(SPR_SKUL, 32773, 6, None, S_SKULL_DIE2), // S_SKULL_DIE1
    s(SPR_SKUL, 32774, 6, a(Action::Scream), S_SKULL_DIE3), // S_SKULL_DIE2
    s(SPR_SKUL, 32775, 6, None, S_SKULL_DIE4), // S_SKULL_DIE3
    s(SPR_SKUL, 32776, 6, a(Action::Fall), S_SKULL_DIE5), // S_SKULL_DIE4
    s(SPR_SKUL, 9, 6, None, S_SKULL_DIE6), // S_SKULL_DIE5
    s(SPR_SKUL, 10, 6, None, S_NULL), // S_SKULL_DIE6
    s(SPR_SPID, 0, 10, a(Action::Look), S_SPID_STND2), // S_SPID_STND
    s(SPR_SPID, 1, 10, a(Action::Look), S_SPID_STND), // S_SPID_STND2
    s(SPR_SPID, 0, 3, a(Action::Metal), S_SPID_RUN2), // S_SPID_RUN1
    s(SPR_SPID, 0, 3, a(Action::Chase), S_SPID_RUN3), // S_SPID_RUN2
    s(SPR_SPID, 1, 3, a(Action::Chase), S_SPID_RUN4), // S_SPID_RUN3
    s(SPR_SPID, 1, 3, a(Action::Chase), S_SPID_RUN5), // S_SPID_RUN4
    s(SPR_SPID, 2, 3, a(Action::Metal), S_SPID_RUN6), // S_SPID_RUN5
    s(SPR_SPID, 2, 3, a(Action::Chase), S_SPID_RUN7), // S_SPID_RUN6
    s(SPR_SPID, 3, 3, a(Action::Chase), S_SPID_RUN8), // S_SPID_RUN7
    s(SPR_SPID, 3, 3, a(Action::Chase), S_SPID_RUN9), // S_SPID_RUN8
    s(SPR_SPID, 4, 3, a(Action::Metal), S_SPID_RUN10), // S_SPID_RUN9
    s(SPR_SPID, 4, 3, a(Action::Chase), S_SPID_RUN11), // S_SPID_RUN10
    s(SPR_SPID, 5, 3, a(Action::Chase), S_SPID_RUN12), // S_SPID_RUN11
    s(SPR_SPID, 5, 3, a(Action::Chase), S_SPID_RUN1), // S_SPID_RUN12
    s(SPR_SPID, 32768, 20, a(Action::FaceTarget), S_SPID_ATK2), // S_SPID_ATK1
    s(SPR_SPID, 32774, 4, a(Action::SPosAttack), S_SPID_ATK3), // S_SPID_ATK2
    s(SPR_SPID, 32775, 4, a(Action::SPosAttack), S_SPID_ATK4), // S_SPID_ATK3
    s(SPR_SPID, 32775, 1, a(Action::SpidRefire), S_SPID_ATK2), // S_SPID_ATK4
    s(SPR_SPID, 8, 3, None, S_SPID_PAIN2), // S_SPID_PAIN
    s(SPR_SPID, 8, 3, a(Action::Pain), S_SPID_RUN1), // S_SPID_PAIN2
    s(SPR_SPID, 9, 20, a(Action::Scream), S_SPID_DIE2), // S_SPID_DIE1
    s(SPR_SPID, 10, 10, a(Action::Fall), S_SPID_DIE3), // S_SPID_DIE2
    s(SPR_SPID, 11, 10, None, S_SPID_DIE4), // S_SPID_DIE3
    s(SPR_SPID, 12, 10, None, S_SPID_DIE5), // S_SPID_DIE4
    s(SPR_SPID, 13, 10, None, S_SPID_DIE6), // S_SPID_DIE5
    s(SPR_SPID, 14, 10, None, S_SPID_DIE7), // S_SPID_DIE6
    s(SPR_SPID, 15, 10, None, S_SPID_DIE8), // S_SPID_DIE7
    s(SPR_SPID, 16, 10, None, S_SPID_DIE9), // S_SPID_DIE8
    s(SPR_SPID, 17, 10, None, S_SPID_DIE10), // S_SPID_DIE9
    s(SPR_SPID, 18, 30, None, S_SPID_DIE11), // S_SPID_DIE10
    s(SPR_SPID, 18, -1, a(Action::BossDeath), S_NULL), // S_SPID_DIE11
    s(SPR_BSPI, 0, 10, a(Action::Look), S_BSPI_STND2), // S_BSPI_STND
    s(SPR_BSPI, 1, 10, a(Action::Look), S_BSPI_STND), // S_BSPI_STND2
    s(SPR_BSPI, 0, 20, None, S_BSPI_RUN1), // S_BSPI_SIGHT
    s(SPR_BSPI, 0, 3, a(Action::BabyMetal), S_BSPI_RUN2), // S_BSPI_RUN1
    s(SPR_BSPI, 0, 3, a(Action::Chase), S_BSPI_RUN3), // S_BSPI_RUN2
    s(SPR_BSPI, 1, 3, a(Action::Chase), S_BSPI_RUN4), // S_BSPI_RUN3
    s(SPR_BSPI, 1, 3, a(Action::Chase), S_BSPI_RUN5), // S_BSPI_RUN4
    s(SPR_BSPI, 2, 3, a(Action::Chase), S_BSPI_RUN6), // S_BSPI_RUN5
    s(SPR_BSPI, 2, 3, a(Action::Chase), S_BSPI_RUN7), // S_BSPI_RUN6
    s(SPR_BSPI, 3, 3, a(Action::BabyMetal), S_BSPI_RUN8), // S_BSPI_RUN7
    s(SPR_BSPI, 3, 3, a(Action::Chase), S_BSPI_RUN9), // S_BSPI_RUN8
    s(SPR_BSPI, 4, 3, a(Action::Chase), S_BSPI_RUN10), // S_BSPI_RUN9
    s(SPR_BSPI, 4, 3, a(Action::Chase), S_BSPI_RUN11), // S_BSPI_RUN10
    s(SPR_BSPI, 5, 3, a(Action::Chase), S_BSPI_RUN12), // S_BSPI_RUN11
    s(SPR_BSPI, 5, 3, a(Action::Chase), S_BSPI_RUN1), // S_BSPI_RUN12
    s(SPR_BSPI, 32768, 20, a(Action::FaceTarget), S_BSPI_ATK2), // S_BSPI_ATK1
    s(SPR_BSPI, 32774, 4, a(Action::BspiAttack), S_BSPI_ATK3), // S_BSPI_ATK2
    s(SPR_BSPI, 32775, 4, None, S_BSPI_ATK4), // S_BSPI_ATK3
    s(SPR_BSPI, 32775, 1, a(Action::SpidRefire), S_BSPI_ATK2), // S_BSPI_ATK4
    s(SPR_BSPI, 8, 3, None, S_BSPI_PAIN2), // S_BSPI_PAIN
    s(SPR_BSPI, 8, 3, a(Action::Pain), S_BSPI_RUN1), // S_BSPI_PAIN2
    s(SPR_BSPI, 9, 20, a(Action::Scream), S_BSPI_DIE2), // S_BSPI_DIE1
    s(SPR_BSPI, 10, 7, a(Action::Fall), S_BSPI_DIE3), // S_BSPI_DIE2
    s(SPR_BSPI, 11, 7, None, S_BSPI_DIE4), // S_BSPI_DIE3
    s(SPR_BSPI, 12, 7, None, S_BSPI_DIE5), // S_BSPI_DIE4
    s(SPR_BSPI, 13, 7, None, S_BSPI_DIE6), // S_BSPI_DIE5
    s(SPR_BSPI, 14, 7, None, S_BSPI_DIE7), // S_BSPI_DIE6
    s(SPR_BSPI, 15, -1, a(Action::BossDeath), S_NULL), // S_BSPI_DIE7
    s(SPR_BSPI, 15, 5, None, S_BSPI_RAISE2), // S_BSPI_RAISE1
    s(SPR_BSPI, 14, 5, None, S_BSPI_RAISE3), // S_BSPI_RAISE2
    s(SPR_BSPI, 13, 5, None, S_BSPI_RAISE4), // S_BSPI_RAISE3
    s(SPR_BSPI, 12, 5, None, S_BSPI_RAISE5), // S_BSPI_RAISE4
    s(SPR_BSPI, 11, 5, None, S_BSPI_RAISE6), // S_BSPI_RAISE5
    s(SPR_BSPI, 10, 5, None, S_BSPI_RAISE7), // S_BSPI_RAISE6
    s(SPR_BSPI, 9, 5, None, S_BSPI_RUN1), // S_BSPI_RAISE7
    s(SPR_APLS, 32768, 5, None, S_ARACH_PLAZ2), // S_ARACH_PLAZ
    s(SPR_APLS, 32769, 5, None, S_ARACH_PLAZ), // S_ARACH_PLAZ2
    s(SPR_APBX, 32768, 5, None, S_ARACH_PLEX2), // S_ARACH_PLEX
    s(SPR_APBX, 32769, 5, None, S_ARACH_PLEX3), // S_ARACH_PLEX2
    s(SPR_APBX, 32770, 5, None, S_ARACH_PLEX4), // S_ARACH_PLEX3
    s(SPR_APBX, 32771, 5, None, S_ARACH_PLEX5), // S_ARACH_PLEX4
    s(SPR_APBX, 32772, 5, None, S_NULL), // S_ARACH_PLEX5
    s(SPR_CYBR, 0, 10, a(Action::Look), S_CYBER_STND2), // S_CYBER_STND
    s(SPR_CYBR, 1, 10, a(Action::Look), S_CYBER_STND), // S_CYBER_STND2
    s(SPR_CYBR, 0, 3, a(Action::Hoof), S_CYBER_RUN2), // S_CYBER_RUN1
    s(SPR_CYBR, 0, 3, a(Action::Chase), S_CYBER_RUN3), // S_CYBER_RUN2
    s(SPR_CYBR, 1, 3, a(Action::Chase), S_CYBER_RUN4), // S_CYBER_RUN3
    s(SPR_CYBR, 1, 3, a(Action::Chase), S_CYBER_RUN5), // S_CYBER_RUN4
    s(SPR_CYBR, 2, 3, a(Action::Chase), S_CYBER_RUN6), // S_CYBER_RUN5
    s(SPR_CYBR, 2, 3, a(Action::Chase), S_CYBER_RUN7), // S_CYBER_RUN6
    s(SPR_CYBR, 3, 3, a(Action::Metal), S_CYBER_RUN8), // S_CYBER_RUN7
    s(SPR_CYBR, 3, 3, a(Action::Chase), S_CYBER_RUN1), // S_CYBER_RUN8
    s(SPR_CYBR, 4, 6, a(Action::FaceTarget), S_CYBER_ATK2), // S_CYBER_ATK1
    s(SPR_CYBR, 5, 12, a(Action::CyberAttack), S_CYBER_ATK3), // S_CYBER_ATK2
    s(SPR_CYBR, 4, 12, a(Action::FaceTarget), S_CYBER_ATK4), // S_CYBER_ATK3
    s(SPR_CYBR, 5, 12, a(Action::CyberAttack), S_CYBER_ATK5), // S_CYBER_ATK4
    s(SPR_CYBR, 4, 12, a(Action::FaceTarget), S_CYBER_ATK6), // S_CYBER_ATK5
    s(SPR_CYBR, 5, 12, a(Action::CyberAttack), S_CYBER_RUN1), // S_CYBER_ATK6
    s(SPR_CYBR, 6, 10, a(Action::Pain), S_CYBER_RUN1), // S_CYBER_PAIN
    s(SPR_CYBR, 7, 10, None, S_CYBER_DIE2), // S_CYBER_DIE1
    s(SPR_CYBR, 8, 10, a(Action::Scream), S_CYBER_DIE3), // S_CYBER_DIE2
    s(SPR_CYBR, 9, 10, None, S_CYBER_DIE4), // S_CYBER_DIE3
    s(SPR_CYBR, 10, 10, None, S_CYBER_DIE5), // S_CYBER_DIE4
    s(SPR_CYBR, 11, 10, None, S_CYBER_DIE6), // S_CYBER_DIE5
    s(SPR_CYBR, 12, 10, a(Action::Fall), S_CYBER_DIE7), // S_CYBER_DIE6
    s(SPR_CYBR, 13, 10, None, S_CYBER_DIE8), // S_CYBER_DIE7
    s(SPR_CYBR, 14, 10, None, S_CYBER_DIE9), // S_CYBER_DIE8
    s(SPR_CYBR, 15, 30, None, S_CYBER_DIE10), // S_CYBER_DIE9
    s(SPR_CYBR, 15, -1, a(Action::BossDeath), S_NULL), // S_CYBER_DIE10
    s(SPR_PAIN, 0, 10, a(Action::Look), S_PAIN_STND), // S_PAIN_STND
    s(SPR_PAIN, 0, 3, a(Action::Chase), S_PAIN_RUN2), // S_PAIN_RUN1
    s(SPR_PAIN, 0, 3, a(Action::Chase), S_PAIN_RUN3), // S_PAIN_RUN2
    s(SPR_PAIN, 1, 3, a(Action::Chase), S_PAIN_RUN4), // S_PAIN_RUN3
    s(SPR_PAIN, 1, 3, a(Action::Chase), S_PAIN_RUN5), // S_PAIN_RUN4
    s(SPR_PAIN, 2, 3, a(Action::Chase), S_PAIN_RUN6), // S_PAIN_RUN5
    s(SPR_PAIN, 2, 3, a(Action::Chase), S_PAIN_RUN1), // S_PAIN_RUN6
    s(SPR_PAIN, 3, 5, a(Action::FaceTarget), S_PAIN_ATK2), // S_PAIN_ATK1
    s(SPR_PAIN, 4, 5, a(Action::FaceTarget), S_PAIN_ATK3), // S_PAIN_ATK2
    s(SPR_PAIN, 32773, 5, a(Action::FaceTarget), S_PAIN_ATK4), // S_PAIN_ATK3
    s(SPR_PAIN, 32773, 0, a(Action::PainAttack), S_PAIN_RUN1), // S_PAIN_ATK4
    s(SPR_PAIN, 6, 6, None, S_PAIN_PAIN2), // S_PAIN_PAIN
    s(SPR_PAIN, 6, 6, a(Action::Pain), S_PAIN_RUN1), // S_PAIN_PAIN2
    s(SPR_PAIN, 32775, 8, None, S_PAIN_DIE2), // S_PAIN_DIE1
    s(SPR_PAIN, 32776, 8, a(Action::Scream), S_PAIN_DIE3), // S_PAIN_DIE2
    s(SPR_PAIN, 32777, 8, None, S_PAIN_DIE4), // S_PAIN_DIE3
    s(SPR_PAIN, 32778, 8, None, S_PAIN_DIE5), // S_PAIN_DIE4
    s(SPR_PAIN, 32779, 8, a(Action::PainDie), S_PAIN_DIE6), // S_PAIN_DIE5
    s(SPR_PAIN, 32780, 8, None, S_NULL), // S_PAIN_DIE6
    s(SPR_PAIN, 12, 8, None, S_PAIN_RAISE2), // S_PAIN_RAISE1
    s(SPR_PAIN, 11, 8, None, S_PAIN_RAISE3), // S_PAIN_RAISE2
    s(SPR_PAIN, 10, 8, None, S_PAIN_RAISE4), // S_PAIN_RAISE3
    s(SPR_PAIN, 9, 8, None, S_PAIN_RAISE5), // S_PAIN_RAISE4
    s(SPR_PAIN, 8, 8, None, S_PAIN_RAISE6), // S_PAIN_RAISE5
    s(SPR_PAIN, 7, 8, None, S_PAIN_RUN1), // S_PAIN_RAISE6
    s(SPR_SSWV, 0, 10, a(Action::Look), S_SSWV_STND2), // S_SSWV_STND
    s(SPR_SSWV, 1, 10, a(Action::Look), S_SSWV_STND), // S_SSWV_STND2
    s(SPR_SSWV, 0, 3, a(Action::Chase), S_SSWV_RUN2), // S_SSWV_RUN1
    s(SPR_SSWV, 0, 3, a(Action::Chase), S_SSWV_RUN3), // S_SSWV_RUN2
    s(SPR_SSWV, 1, 3, a(Action::Chase), S_SSWV_RUN4), // S_SSWV_RUN3
    s(SPR_SSWV, 1, 3, a(Action::Chase), S_SSWV_RUN5), // S_SSWV_RUN4
    s(SPR_SSWV, 2, 3, a(Action::Chase), S_SSWV_RUN6), // S_SSWV_RUN5
    s(SPR_SSWV, 2, 3, a(Action::Chase), S_SSWV_RUN7), // S_SSWV_RUN6
    s(SPR_SSWV, 3, 3, a(Action::Chase), S_SSWV_RUN8), // S_SSWV_RUN7
    s(SPR_SSWV, 3, 3, a(Action::Chase), S_SSWV_RUN1), // S_SSWV_RUN8
    s(SPR_SSWV, 4, 10, a(Action::FaceTarget), S_SSWV_ATK2), // S_SSWV_ATK1
    s(SPR_SSWV, 5, 10, a(Action::FaceTarget), S_SSWV_ATK3), // S_SSWV_ATK2
    s(SPR_SSWV, 32774, 4, a(Action::CPosAttack), S_SSWV_ATK4), // S_SSWV_ATK3
    s(SPR_SSWV, 5, 6, a(Action::FaceTarget), S_SSWV_ATK5), // S_SSWV_ATK4
    s(SPR_SSWV, 32774, 4, a(Action::CPosAttack), S_SSWV_ATK6), // S_SSWV_ATK5
    s(SPR_SSWV, 5, 1, a(Action::CPosRefire), S_SSWV_ATK2), // S_SSWV_ATK6
    s(SPR_SSWV, 7, 3, None, S_SSWV_PAIN2), // S_SSWV_PAIN
    s(SPR_SSWV, 7, 3, a(Action::Pain), S_SSWV_RUN1), // S_SSWV_PAIN2
    s(SPR_SSWV, 8, 5, None, S_SSWV_DIE2), // S_SSWV_DIE1
    s(SPR_SSWV, 9, 5, a(Action::Scream), S_SSWV_DIE3), // S_SSWV_DIE2
    s(SPR_SSWV, 10, 5, a(Action::Fall), S_SSWV_DIE4), // S_SSWV_DIE3
    s(SPR_SSWV, 11, 5, None, S_SSWV_DIE5), // S_SSWV_DIE4
    s(SPR_SSWV, 12, -1, None, S_NULL), // S_SSWV_DIE5
    s(SPR_SSWV, 13, 5, None, S_SSWV_XDIE2), // S_SSWV_XDIE1
    s(SPR_SSWV, 14, 5, a(Action::XScream), S_SSWV_XDIE3), // S_SSWV_XDIE2
    s(SPR_SSWV, 15, 5, a(Action::Fall), S_SSWV_XDIE4), // S_SSWV_XDIE3
    s(SPR_SSWV, 16, 5, None, S_SSWV_XDIE5), // S_SSWV_XDIE4
    s(SPR_SSWV, 17, 5, None, S_SSWV_XDIE6), // S_SSWV_XDIE5
    s(SPR_SSWV, 18, 5, None, S_SSWV_XDIE7), // S_SSWV_XDIE6
    s(SPR_SSWV, 19, 5, None, S_SSWV_XDIE8), // S_SSWV_XDIE7
    s(SPR_SSWV, 20, 5, None, S_SSWV_XDIE9), // S_SSWV_XDIE8
    s(SPR_SSWV, 21, -1, None, S_NULL), // S_SSWV_XDIE9
    s(SPR_SSWV, 12, 5, None, S_SSWV_RAISE2), // S_SSWV_RAISE1
    s(SPR_SSWV, 11, 5, None, S_SSWV_RAISE3), // S_SSWV_RAISE2
    s(SPR_SSWV, 10, 5, None, S_SSWV_RAISE4), // S_SSWV_RAISE3
    s(SPR_SSWV, 9, 5, None, S_SSWV_RAISE5), // S_SSWV_RAISE4
    s(SPR_SSWV, 8, 5, None, S_SSWV_RUN1), // S_SSWV_RAISE5
    s(SPR_KEEN, 0, -1, None, S_KEENSTND), // S_KEENSTND
    s(SPR_KEEN, 0, 6, None, S_COMMKEEN2), // S_COMMKEEN
    s(SPR_KEEN, 1, 6, None, S_COMMKEEN3), // S_COMMKEEN2
    s(SPR_KEEN, 2, 6, a(Action::Scream), S_COMMKEEN4), // S_COMMKEEN3
    s(SPR_KEEN, 3, 6, None, S_COMMKEEN5), // S_COMMKEEN4
    s(SPR_KEEN, 4, 6, None, S_COMMKEEN6), // S_COMMKEEN5
    s(SPR_KEEN, 5, 6, None, S_COMMKEEN7), // S_COMMKEEN6
    s(SPR_KEEN, 6, 6, None, S_COMMKEEN8), // S_COMMKEEN7
    s(SPR_KEEN, 7, 6, None, S_COMMKEEN9), // S_COMMKEEN8
    s(SPR_KEEN, 8, 6, None, S_COMMKEEN10), // S_COMMKEEN9
    s(SPR_KEEN, 9, 6, None, S_COMMKEEN11), // S_COMMKEEN10
    s(SPR_KEEN, 10, 6, a(Action::KeenDie), S_COMMKEEN12), // S_COMMKEEN11
    s(SPR_KEEN, 11, -1, None, S_NULL), // S_COMMKEEN12
    s(SPR_KEEN, 12, 4, None, S_KEENPAIN2), // S_KEENPAIN
    s(SPR_KEEN, 12, 8, a(Action::Pain), S_KEENSTND), // S_KEENPAIN2
    s(SPR_BBRN, 0, -1, None, S_NULL), // S_BRAIN
    s(SPR_BBRN, 1, 36, a(Action::BrainPain), S_BRAIN), // S_BRAIN_PAIN
    s(SPR_BBRN, 0, 100, a(Action::BrainScream), S_BRAIN_DIE2), // S_BRAIN_DIE1
    s(SPR_BBRN, 0, 10, None, S_BRAIN_DIE3), // S_BRAIN_DIE2
    s(SPR_BBRN, 0, 10, None, S_BRAIN_DIE4), // S_BRAIN_DIE3
    s(SPR_BBRN, 0, -1, a(Action::BrainDie), S_NULL), // S_BRAIN_DIE4
    s(SPR_SSWV, 0, 10, a(Action::Look), S_BRAINEYE), // S_BRAINEYE
    s(SPR_SSWV, 0, 181, a(Action::BrainAwake), S_BRAINEYE1), // S_BRAINEYESEE
    s(SPR_SSWV, 0, 150, a(Action::BrainSpit), S_BRAINEYE1), // S_BRAINEYE1
    s(SPR_BOSF, 32768, 3, a(Action::SpawnSound), S_SPAWN2), // S_SPAWN1
    s(SPR_BOSF, 32769, 3, a(Action::SpawnFly), S_SPAWN3), // S_SPAWN2
    s(SPR_BOSF, 32770, 3, a(Action::SpawnFly), S_SPAWN4), // S_SPAWN3
    s(SPR_BOSF, 32771, 3, a(Action::SpawnFly), S_SPAWN1), // S_SPAWN4
    s(SPR_FIRE, 32768, 4, a(Action::Fire), S_SPAWNFIRE2), // S_SPAWNFIRE1
    s(SPR_FIRE, 32769, 4, a(Action::Fire), S_SPAWNFIRE3), // S_SPAWNFIRE2
    s(SPR_FIRE, 32770, 4, a(Action::Fire), S_SPAWNFIRE4), // S_SPAWNFIRE3
    s(SPR_FIRE, 32771, 4, a(Action::Fire), S_SPAWNFIRE5), // S_SPAWNFIRE4
    s(SPR_FIRE, 32772, 4, a(Action::Fire), S_SPAWNFIRE6), // S_SPAWNFIRE5
    s(SPR_FIRE, 32773, 4, a(Action::Fire), S_SPAWNFIRE7), // S_SPAWNFIRE6
    s(SPR_FIRE, 32774, 4, a(Action::Fire), S_SPAWNFIRE8), // S_SPAWNFIRE7
    s(SPR_FIRE, 32775, 4, a(Action::Fire), S_NULL), // S_SPAWNFIRE8
    s(SPR_MISL, 32769, 10, None, S_BRAINEXPLODE2), // S_BRAINEXPLODE1
    s(SPR_MISL, 32770, 10, None, S_BRAINEXPLODE3), // S_BRAINEXPLODE2
    s(SPR_MISL, 32771, 10, a(Action::BrainExplode), S_NULL), // S_BRAINEXPLODE3
    s(SPR_ARM1, 0, 6, None, S_ARM1A), // S_ARM1
    s(SPR_ARM1, 32769, 7, None, S_ARM1), // S_ARM1A
    s(SPR_ARM2, 0, 6, None, S_ARM2A), // S_ARM2
    s(SPR_ARM2, 32769, 6, None, S_ARM2), // S_ARM2A
    s(SPR_BAR1, 0, 6, None, S_BAR2), // S_BAR1
    s(SPR_BAR1, 1, 6, None, S_BAR1), // S_BAR2
    s(SPR_BEXP, 32768, 5, None, S_BEXP2), // S_BEXP
    s(SPR_BEXP, 32769, 5, a(Action::Scream), S_BEXP3), // S_BEXP2
    s(SPR_BEXP, 32770, 5, None, S_BEXP4), // S_BEXP3
    s(SPR_BEXP, 32771, 10, a(Action::Explode), S_BEXP5), // S_BEXP4
    s(SPR_BEXP, 32772, 10, None, S_NULL), // S_BEXP5
    s(SPR_FCAN, 32768, 4, None, S_BBAR2), // S_BBAR1
    s(SPR_FCAN, 32769, 4, None, S_BBAR3), // S_BBAR2
    s(SPR_FCAN, 32770, 4, None, S_BBAR1), // S_BBAR3
    s(SPR_BON1, 0, 6, None, S_BON1A), // S_BON1
    s(SPR_BON1, 1, 6, None, S_BON1B), // S_BON1A
    s(SPR_BON1, 2, 6, None, S_BON1C), // S_BON1B
    s(SPR_BON1, 3, 6, None, S_BON1D), // S_BON1C
    s(SPR_BON1, 2, 6, None, S_BON1E), // S_BON1D
    s(SPR_BON1, 1, 6, None, S_BON1), // S_BON1E
    s(SPR_BON2, 0, 6, None, S_BON2A), // S_BON2
    s(SPR_BON2, 1, 6, None, S_BON2B), // S_BON2A
    s(SPR_BON2, 2, 6, None, S_BON2C), // S_BON2B
    s(SPR_BON2, 3, 6, None, S_BON2D), // S_BON2C
    s(SPR_BON2, 2, 6, None, S_BON2E), // S_BON2D
    s(SPR_BON2, 1, 6, None, S_BON2), // S_BON2E
    s(SPR_BKEY, 0, 10, None, S_BKEY2), // S_BKEY
    s(SPR_BKEY, 32769, 10, None, S_BKEY), // S_BKEY2
    s(SPR_RKEY, 0, 10, None, S_RKEY2), // S_RKEY
    s(SPR_RKEY, 32769, 10, None, S_RKEY), // S_RKEY2
    s(SPR_YKEY, 0, 10, None, S_YKEY2), // S_YKEY
    s(SPR_YKEY, 32769, 10, None, S_YKEY), // S_YKEY2
    s(SPR_BSKU, 0, 10, None, S_BSKULL2), // S_BSKULL
    s(SPR_BSKU, 32769, 10, None, S_BSKULL), // S_BSKULL2
    s(SPR_RSKU, 0, 10, None, S_RSKULL2), // S_RSKULL
    s(SPR_RSKU, 32769, 10, None, S_RSKULL), // S_RSKULL2
    s(SPR_YSKU, 0, 10, None, S_YSKULL2), // S_YSKULL
    s(SPR_YSKU, 32769, 10, None, S_YSKULL), // S_YSKULL2
    s(SPR_STIM, 0, -1, None, S_NULL), // S_STIM
    s(SPR_MEDI, 0, -1, None, S_NULL), // S_MEDI
    s(SPR_SOUL, 32768, 6, None, S_SOUL2), // S_SOUL
    s(SPR_SOUL, 32769, 6, None, S_SOUL3), // S_SOUL2
    s(SPR_SOUL, 32770, 6, None, S_SOUL4), // S_SOUL3
    s(SPR_SOUL, 32771, 6, None, S_SOUL5), // S_SOUL4
    s(SPR_SOUL, 32770, 6, None, S_SOUL6), // S_SOUL5
    s(SPR_SOUL, 32769, 6, None, S_SOUL), // S_SOUL6
    s(SPR_PINV, 32768, 6, None, S_PINV2), // S_PINV
    s(SPR_PINV, 32769, 6, None, S_PINV3), // S_PINV2
    s(SPR_PINV, 32770, 6, None, S_PINV4), // S_PINV3
    s(SPR_PINV, 32771, 6, None, S_PINV), // S_PINV4
    s(SPR_PSTR, 32768, -1, None, S_NULL), // S_PSTR
    s(SPR_PINS, 32768, 6, None, S_PINS2), // S_PINS
    s(SPR_PINS, 32769, 6, None, S_PINS3), // S_PINS2
    s(SPR_PINS, 32770, 6, None, S_PINS4), // S_PINS3
    s(SPR_PINS, 32771, 6, None, S_PINS), // S_PINS4
    s(SPR_MEGA, 32768, 6, None, S_MEGA2), // S_MEGA
    s(SPR_MEGA, 32769, 6, None, S_MEGA3), // S_MEGA2
    s(SPR_MEGA, 32770, 6, None, S_MEGA4), // S_MEGA3
    s(SPR_MEGA, 32771, 6, None, S_MEGA), // S_MEGA4
    s(SPR_SUIT, 32768, -1, None, S_NULL), // S_SUIT
    s(SPR_PMAP, 32768, 6, None, S_PMAP2), // S_PMAP
    s(SPR_PMAP, 32769, 6, None, S_PMAP3), // S_PMAP2
    s(SPR_PMAP, 32770, 6, None, S_PMAP4), // S_PMAP3
    s(SPR_PMAP, 32771, 6, None, S_PMAP5), // S_PMAP4
    s(SPR_PMAP, 32770, 6, None, S_PMAP6), // S_PMAP5
    s(SPR_PMAP, 32769, 6, None, S_PMAP), // S_PMAP6
    s(SPR_PVIS, 32768, 6, None, S_PVIS2), // S_PVIS
    s(SPR_PVIS, 1, 6, None, S_PVIS), // S_PVIS2
    s(SPR_CLIP, 0, -1, None, S_NULL), // S_CLIP
    s(SPR_AMMO, 0, -1, None, S_NULL), // S_AMMO
    s(SPR_ROCK, 0, -1, None, S_NULL), // S_ROCK
    s(SPR_BROK, 0, -1, None, S_NULL), // S_BROK
    s(SPR_CELL, 0, -1, None, S_NULL), // S_CELL
    s(SPR_CELP, 0, -1, None, S_NULL), // S_CELP
    s(SPR_SHEL, 0, -1, None, S_NULL), // S_SHEL
    s(SPR_SBOX, 0, -1, None, S_NULL), // S_SBOX
    s(SPR_BPAK, 0, -1, None, S_NULL), // S_BPAK
    s(SPR_BFUG, 0, -1, None, S_NULL), // S_BFUG
    s(SPR_MGUN, 0, -1, None, S_NULL), // S_MGUN
    s(SPR_CSAW, 0, -1, None, S_NULL), // S_CSAW
    s(SPR_LAUN, 0, -1, None, S_NULL), // S_LAUN
    s(SPR_PLAS, 0, -1, None, S_NULL), // S_PLAS
    s(SPR_SHOT, 0, -1, None, S_NULL), // S_SHOT
    s(SPR_SGN2, 0, -1, None, S_NULL), // S_SHOT2
    s(SPR_COLU, 32768, -1, None, S_NULL), // S_COLU
    s(SPR_SMT2, 0, -1, None, S_NULL), // S_STALAG
    s(SPR_GOR1, 0, 10, None, S_BLOODYTWITCH2), // S_BLOODYTWITCH
    s(SPR_GOR1, 1, 15, None, S_BLOODYTWITCH3), // S_BLOODYTWITCH2
    s(SPR_GOR1, 2, 8, None, S_BLOODYTWITCH4), // S_BLOODYTWITCH3
    s(SPR_GOR1, 1, 6, None, S_BLOODYTWITCH), // S_BLOODYTWITCH4
    s(SPR_PLAY, 13, -1, None, S_NULL), // S_DEADTORSO
    s(SPR_PLAY, 18, -1, None, S_NULL), // S_DEADBOTTOM
    s(SPR_POL2, 0, -1, None, S_NULL), // S_HEADSONSTICK
    s(SPR_POL5, 0, -1, None, S_NULL), // S_GIBS
    s(SPR_POL4, 0, -1, None, S_NULL), // S_HEADONASTICK
    s(SPR_POL3, 32768, 6, None, S_HEADCANDLES2), // S_HEADCANDLES
    s(SPR_POL3, 32769, 6, None, S_HEADCANDLES), // S_HEADCANDLES2
    s(SPR_POL1, 0, -1, None, S_NULL), // S_DEADSTICK
    s(SPR_POL6, 0, 6, None, S_LIVESTICK2), // S_LIVESTICK
    s(SPR_POL6, 1, 8, None, S_LIVESTICK), // S_LIVESTICK2
    s(SPR_GOR2, 0, -1, None, S_NULL), // S_MEAT2
    s(SPR_GOR3, 0, -1, None, S_NULL), // S_MEAT3
    s(SPR_GOR4, 0, -1, None, S_NULL), // S_MEAT4
    s(SPR_GOR5, 0, -1, None, S_NULL), // S_MEAT5
    s(SPR_SMIT, 0, -1, None, S_NULL), // S_STALAGTITE
    s(SPR_COL1, 0, -1, None, S_NULL), // S_TALLGRNCOL
    s(SPR_COL2, 0, -1, None, S_NULL), // S_SHRTGRNCOL
    s(SPR_COL3, 0, -1, None, S_NULL), // S_TALLREDCOL
    s(SPR_COL4, 0, -1, None, S_NULL), // S_SHRTREDCOL
    s(SPR_CAND, 32768, -1, None, S_NULL), // S_CANDLESTIK
    s(SPR_CBRA, 32768, -1, None, S_NULL), // S_CANDELABRA
    s(SPR_COL6, 0, -1, None, S_NULL), // S_SKULLCOL
    s(SPR_TRE1, 0, -1, None, S_NULL), // S_TORCHTREE
    s(SPR_TRE2, 0, -1, None, S_NULL), // S_BIGTREE
    s(SPR_ELEC, 0, -1, None, S_NULL), // S_TECHPILLAR
    s(SPR_CEYE, 32768, 6, None, S_EVILEYE2), // S_EVILEYE
    s(SPR_CEYE, 32769, 6, None, S_EVILEYE3), // S_EVILEYE2
    s(SPR_CEYE, 32770, 6, None, S_EVILEYE4), // S_EVILEYE3
    s(SPR_CEYE, 32769, 6, None, S_EVILEYE), // S_EVILEYE4
    s(SPR_FSKU, 32768, 6, None, S_FLOATSKULL2), // S_FLOATSKULL
    s(SPR_FSKU, 32769, 6, None, S_FLOATSKULL3), // S_FLOATSKULL2
    s(SPR_FSKU, 32770, 6, None, S_FLOATSKULL), // S_FLOATSKULL3
    s(SPR_COL5, 0, 14, None, S_HEARTCOL2), // S_HEARTCOL
    s(SPR_COL5, 1, 14, None, S_HEARTCOL), // S_HEARTCOL2
    s(SPR_TBLU, 32768, 4, None, S_BLUETORCH2), // S_BLUETORCH
    s(SPR_TBLU, 32769, 4, None, S_BLUETORCH3), // S_BLUETORCH2
    s(SPR_TBLU, 32770, 4, None, S_BLUETORCH4), // S_BLUETORCH3
    s(SPR_TBLU, 32771, 4, None, S_BLUETORCH), // S_BLUETORCH4
    s(SPR_TGRN, 32768, 4, None, S_GREENTORCH2), // S_GREENTORCH
    s(SPR_TGRN, 32769, 4, None, S_GREENTORCH3), // S_GREENTORCH2
    s(SPR_TGRN, 32770, 4, None, S_GREENTORCH4), // S_GREENTORCH3
    s(SPR_TGRN, 32771, 4, None, S_GREENTORCH), // S_GREENTORCH4
    s(SPR_TRED, 32768, 4, None, S_REDTORCH2), // S_REDTORCH
    s(SPR_TRED, 32769, 4, None, S_REDTORCH3), // S_REDTORCH2
    s(SPR_TRED, 32770, 4, None, S_REDTORCH4), // S_REDTORCH3
    s(SPR_TRED, 32771, 4, None, S_REDTORCH), // S_REDTORCH4
    s(SPR_SMBT, 32768, 4, None, S_BTORCHSHRT2), // S_BTORCHSHRT
    s(SPR_SMBT, 32769, 4, None, S_BTORCHSHRT3), // S_BTORCHSHRT2
    s(SPR_SMBT, 32770, 4, None, S_BTORCHSHRT4), // S_BTORCHSHRT3
    s(SPR_SMBT, 32771, 4, None, S_BTORCHSHRT), // S_BTORCHSHRT4
    s(SPR_SMGT, 32768, 4, None, S_GTORCHSHRT2), // S_GTORCHSHRT
    s(SPR_SMGT, 32769, 4, None, S_GTORCHSHRT3), // S_GTORCHSHRT2
    s(SPR_SMGT, 32770, 4, None, S_GTORCHSHRT4), // S_GTORCHSHRT3
    s(SPR_SMGT, 32771, 4, None, S_GTORCHSHRT), // S_GTORCHSHRT4
    s(SPR_SMRT, 32768, 4, None, S_RTORCHSHRT2), // S_RTORCHSHRT
    s(SPR_SMRT, 32769, 4, None, S_RTORCHSHRT3), // S_RTORCHSHRT2
    s(SPR_SMRT, 32770, 4, None, S_RTORCHSHRT4), // S_RTORCHSHRT3
    s(SPR_SMRT, 32771, 4, None, S_RTORCHSHRT), // S_RTORCHSHRT4
    s(SPR_HDB1, 0, -1, None, S_NULL), // S_HANGNOGUTS
    s(SPR_HDB2, 0, -1, None, S_NULL), // S_HANGBNOBRAIN
    s(SPR_HDB3, 0, -1, None, S_NULL), // S_HANGTLOOKDN
    s(SPR_HDB4, 0, -1, None, S_NULL), // S_HANGTSKULL
    s(SPR_HDB5, 0, -1, None, S_NULL), // S_HANGTLOOKUP
    s(SPR_HDB6, 0, -1, None, S_NULL), // S_HANGTNOBRAIN
    s(SPR_POB1, 0, -1, None, S_NULL), // S_COLONGIBS
    s(SPR_POB2, 0, -1, None, S_NULL), // S_SMALLPOOL
    s(SPR_BRS1, 0, -1, None, S_NULL), // S_BRAINSTEM
    s(SPR_TLMP, 32768, 4, None, S_TECHLAMP2), // S_TECHLAMP
    s(SPR_TLMP, 32769, 4, None, S_TECHLAMP3), // S_TECHLAMP2
    s(SPR_TLMP, 32770, 4, None, S_TECHLAMP4), // S_TECHLAMP3
    s(SPR_TLMP, 32771, 4, None, S_TECHLAMP), // S_TECHLAMP4
    s(SPR_TLP2, 32768, 4, None, S_TECH2LAMP2), // S_TECH2LAMP
    s(SPR_TLP2, 32769, 4, None, S_TECH2LAMP3), // S_TECH2LAMP2
    s(SPR_TLP2, 32770, 4, None, S_TECH2LAMP4), // S_TECH2LAMP3
    s(SPR_TLP2, 32771, 4, None, S_TECH2LAMP), // S_TECH2LAMP4
];

/// The original's `mobjinfo`, in the order of the `MT_` numbers. A field that is
/// not named is 0, which is also `S_NULL` and `SFX_NONE`.
pub const MOBJINFO: [MobjInfo; NUMMOBJTYPES] = [
    // MT_PLAYER
    MobjInfo {
        doomednum: -1,
        spawnstate: S_PLAY,
        spawnhealth: 100,
        seestate: S_PLAY_RUN1,
        painstate: S_PLAY_PAIN,
        painchance: 255,
        painsound: SFX_PLPAIN,
        missilestate: S_PLAY_ATK1,
        deathstate: S_PLAY_DIE1,
        xdeathstate: S_PLAY_XDIE1,
        deathsound: SFX_PLDETH,
        radius: 16 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SHOOTABLE | MF_DROPOFF | MF_PICKUP | MF_NOTDMATCH,
        ..ZERO
    },
    // MT_POSSESSED
    MobjInfo {
        doomednum: 3004,
        spawnstate: S_POSS_STND,
        spawnhealth: 20,
        seestate: S_POSS_RUN1,
        seesound: SFX_POSIT1,
        reactiontime: 8,
        attacksound: SFX_PISTOL,
        painstate: S_POSS_PAIN,
        painchance: 200,
        painsound: SFX_POPAIN,
        missilestate: S_POSS_ATK1,
        deathstate: S_POSS_DIE1,
        xdeathstate: S_POSS_XDIE1,
        deathsound: SFX_PODTH1,
        speed: 8,
        radius: 20 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 100,
        activesound: SFX_POSACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_POSS_RAISE1,
        ..ZERO
    },
    // MT_SHOTGUY
    MobjInfo {
        doomednum: 9,
        spawnstate: S_SPOS_STND,
        spawnhealth: 30,
        seestate: S_SPOS_RUN1,
        seesound: SFX_POSIT2,
        reactiontime: 8,
        painstate: S_SPOS_PAIN,
        painchance: 170,
        painsound: SFX_POPAIN,
        missilestate: S_SPOS_ATK1,
        deathstate: S_SPOS_DIE1,
        xdeathstate: S_SPOS_XDIE1,
        deathsound: SFX_PODTH2,
        speed: 8,
        radius: 20 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 100,
        activesound: SFX_POSACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_SPOS_RAISE1,
        ..ZERO
    },
    // MT_VILE
    MobjInfo {
        doomednum: 64,
        spawnstate: S_VILE_STND,
        spawnhealth: 700,
        seestate: S_VILE_RUN1,
        seesound: SFX_VILSIT,
        reactiontime: 8,
        painstate: S_VILE_PAIN,
        painchance: 10,
        painsound: SFX_VIPAIN,
        missilestate: S_VILE_ATK1,
        deathstate: S_VILE_DIE1,
        deathsound: SFX_VILDTH,
        speed: 15,
        radius: 20 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 500,
        activesound: SFX_VILACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        ..ZERO
    },
    // MT_FIRE
    MobjInfo {
        doomednum: -1,
        spawnstate: S_FIRE1,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_UNDEAD
    MobjInfo {
        doomednum: 66,
        spawnstate: S_SKEL_STND,
        spawnhealth: 300,
        seestate: S_SKEL_RUN1,
        seesound: SFX_SKESIT,
        reactiontime: 8,
        painstate: S_SKEL_PAIN,
        painchance: 100,
        painsound: SFX_POPAIN,
        meleestate: S_SKEL_FIST1,
        missilestate: S_SKEL_MISS1,
        deathstate: S_SKEL_DIE1,
        deathsound: SFX_SKEDTH,
        speed: 10,
        radius: 20 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 500,
        activesound: SFX_SKEACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_SKEL_RAISE1,
        ..ZERO
    },
    // MT_TRACER
    MobjInfo {
        doomednum: -1,
        spawnstate: S_TRACER,
        spawnhealth: 1000,
        seesound: SFX_SKEATK,
        reactiontime: 8,
        deathstate: S_TRACEEXP1,
        deathsound: SFX_BAREXP,
        speed: 10 * FRACUNIT,
        radius: 11 * FRACUNIT,
        height: 8 * FRACUNIT,
        mass: 100,
        damage: 10,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_SMOKE
    MobjInfo {
        doomednum: -1,
        spawnstate: S_SMOKE1,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_FATSO
    MobjInfo {
        doomednum: 67,
        spawnstate: S_FATT_STND,
        spawnhealth: 600,
        seestate: S_FATT_RUN1,
        seesound: SFX_MANSIT,
        reactiontime: 8,
        painstate: S_FATT_PAIN,
        painchance: 80,
        painsound: SFX_MNPAIN,
        missilestate: S_FATT_ATK1,
        deathstate: S_FATT_DIE1,
        deathsound: SFX_MANDTH,
        speed: 8,
        radius: 48 * FRACUNIT,
        height: 64 * FRACUNIT,
        mass: 1000,
        activesound: SFX_POSACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_FATT_RAISE1,
        ..ZERO
    },
    // MT_FATSHOT
    MobjInfo {
        doomednum: -1,
        spawnstate: S_FATSHOT1,
        spawnhealth: 1000,
        seesound: SFX_FIRSHT,
        reactiontime: 8,
        deathstate: S_FATSHOTX1,
        deathsound: SFX_FIRXPL,
        speed: 20 * FRACUNIT,
        radius: 6 * FRACUNIT,
        height: 8 * FRACUNIT,
        mass: 100,
        damage: 8,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_CHAINGUY
    MobjInfo {
        doomednum: 65,
        spawnstate: S_CPOS_STND,
        spawnhealth: 70,
        seestate: S_CPOS_RUN1,
        seesound: SFX_POSIT2,
        reactiontime: 8,
        painstate: S_CPOS_PAIN,
        painchance: 170,
        painsound: SFX_POPAIN,
        missilestate: S_CPOS_ATK1,
        deathstate: S_CPOS_DIE1,
        xdeathstate: S_CPOS_XDIE1,
        deathsound: SFX_PODTH2,
        speed: 8,
        radius: 20 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 100,
        activesound: SFX_POSACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_CPOS_RAISE1,
        ..ZERO
    },
    // MT_TROOP
    MobjInfo {
        doomednum: 3001,
        spawnstate: S_TROO_STND,
        spawnhealth: 60,
        seestate: S_TROO_RUN1,
        seesound: SFX_BGSIT1,
        reactiontime: 8,
        painstate: S_TROO_PAIN,
        painchance: 200,
        painsound: SFX_POPAIN,
        meleestate: S_TROO_ATK1,
        missilestate: S_TROO_ATK1,
        deathstate: S_TROO_DIE1,
        xdeathstate: S_TROO_XDIE1,
        deathsound: SFX_BGDTH1,
        speed: 8,
        radius: 20 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 100,
        activesound: SFX_BGACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_TROO_RAISE1,
        ..ZERO
    },
    // MT_SERGEANT
    MobjInfo {
        doomednum: 3002,
        spawnstate: S_SARG_STND,
        spawnhealth: 150,
        seestate: S_SARG_RUN1,
        seesound: SFX_SGTSIT,
        reactiontime: 8,
        attacksound: SFX_SGTATK,
        painstate: S_SARG_PAIN,
        painchance: 180,
        painsound: SFX_DMPAIN,
        meleestate: S_SARG_ATK1,
        deathstate: S_SARG_DIE1,
        deathsound: SFX_SGTDTH,
        speed: 10,
        radius: 30 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 400,
        activesound: SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_SARG_RAISE1,
        ..ZERO
    },
    // MT_SHADOWS
    MobjInfo {
        doomednum: 58,
        spawnstate: S_SARG_STND,
        spawnhealth: 150,
        seestate: S_SARG_RUN1,
        seesound: SFX_SGTSIT,
        reactiontime: 8,
        attacksound: SFX_SGTATK,
        painstate: S_SARG_PAIN,
        painchance: 180,
        painsound: SFX_DMPAIN,
        meleestate: S_SARG_ATK1,
        deathstate: S_SARG_DIE1,
        deathsound: SFX_SGTDTH,
        speed: 10,
        radius: 30 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 400,
        activesound: SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_SHADOW | MF_COUNTKILL,
        raisestate: S_SARG_RAISE1,
        ..ZERO
    },
    // MT_HEAD
    MobjInfo {
        doomednum: 3005,
        spawnstate: S_HEAD_STND,
        spawnhealth: 400,
        seestate: S_HEAD_RUN1,
        seesound: SFX_CACSIT,
        reactiontime: 8,
        painstate: S_HEAD_PAIN,
        painchance: 128,
        painsound: SFX_DMPAIN,
        missilestate: S_HEAD_ATK1,
        deathstate: S_HEAD_DIE1,
        deathsound: SFX_CACDTH,
        speed: 8,
        radius: 31 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 400,
        activesound: SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY | MF_COUNTKILL,
        raisestate: S_HEAD_RAISE1,
        ..ZERO
    },
    // MT_BRUISER
    MobjInfo {
        doomednum: 3003,
        spawnstate: S_BOSS_STND,
        spawnhealth: 1000,
        seestate: S_BOSS_RUN1,
        seesound: SFX_BRSSIT,
        reactiontime: 8,
        painstate: S_BOSS_PAIN,
        painchance: 50,
        painsound: SFX_DMPAIN,
        meleestate: S_BOSS_ATK1,
        missilestate: S_BOSS_ATK1,
        deathstate: S_BOSS_DIE1,
        deathsound: SFX_BRSDTH,
        speed: 8,
        radius: 24 * FRACUNIT,
        height: 64 * FRACUNIT,
        mass: 1000,
        activesound: SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_BOSS_RAISE1,
        ..ZERO
    },
    // MT_BRUISERSHOT
    MobjInfo {
        doomednum: -1,
        spawnstate: S_BRBALL1,
        spawnhealth: 1000,
        seesound: SFX_FIRSHT,
        reactiontime: 8,
        deathstate: S_BRBALLX1,
        deathsound: SFX_FIRXPL,
        speed: 15 * FRACUNIT,
        radius: 6 * FRACUNIT,
        height: 8 * FRACUNIT,
        mass: 100,
        damage: 8,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_KNIGHT
    MobjInfo {
        doomednum: 69,
        spawnstate: S_BOS2_STND,
        spawnhealth: 500,
        seestate: S_BOS2_RUN1,
        seesound: SFX_KNTSIT,
        reactiontime: 8,
        painstate: S_BOS2_PAIN,
        painchance: 50,
        painsound: SFX_DMPAIN,
        meleestate: S_BOS2_ATK1,
        missilestate: S_BOS2_ATK1,
        deathstate: S_BOS2_DIE1,
        deathsound: SFX_KNTDTH,
        speed: 8,
        radius: 24 * FRACUNIT,
        height: 64 * FRACUNIT,
        mass: 1000,
        activesound: SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_BOS2_RAISE1,
        ..ZERO
    },
    // MT_SKULL
    MobjInfo {
        doomednum: 3006,
        spawnstate: S_SKULL_STND,
        spawnhealth: 100,
        seestate: S_SKULL_RUN1,
        reactiontime: 8,
        attacksound: SFX_SKLATK,
        painstate: S_SKULL_PAIN,
        painchance: 256,
        painsound: SFX_DMPAIN,
        missilestate: S_SKULL_ATK1,
        deathstate: S_SKULL_DIE1,
        deathsound: SFX_FIRXPL,
        speed: 8,
        radius: 16 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 50,
        damage: 3,
        activesound: SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_SPIDER
    MobjInfo {
        doomednum: 7,
        spawnstate: S_SPID_STND,
        spawnhealth: 3000,
        seestate: S_SPID_RUN1,
        seesound: SFX_SPISIT,
        reactiontime: 8,
        attacksound: SFX_SHOTGN,
        painstate: S_SPID_PAIN,
        painchance: 40,
        painsound: SFX_DMPAIN,
        missilestate: S_SPID_ATK1,
        deathstate: S_SPID_DIE1,
        deathsound: SFX_SPIDTH,
        speed: 12,
        radius: 128 * FRACUNIT,
        height: 100 * FRACUNIT,
        mass: 1000,
        activesound: SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        ..ZERO
    },
    // MT_BABY
    MobjInfo {
        doomednum: 68,
        spawnstate: S_BSPI_STND,
        spawnhealth: 500,
        seestate: S_BSPI_SIGHT,
        seesound: SFX_BSPSIT,
        reactiontime: 8,
        painstate: S_BSPI_PAIN,
        painchance: 128,
        painsound: SFX_DMPAIN,
        missilestate: S_BSPI_ATK1,
        deathstate: S_BSPI_DIE1,
        deathsound: SFX_BSPDTH,
        speed: 12,
        radius: 64 * FRACUNIT,
        height: 64 * FRACUNIT,
        mass: 600,
        activesound: SFX_BSPACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_BSPI_RAISE1,
        ..ZERO
    },
    // MT_CYBORG
    MobjInfo {
        doomednum: 16,
        spawnstate: S_CYBER_STND,
        spawnhealth: 4000,
        seestate: S_CYBER_RUN1,
        seesound: SFX_CYBSIT,
        reactiontime: 8,
        painstate: S_CYBER_PAIN,
        painchance: 20,
        painsound: SFX_DMPAIN,
        missilestate: S_CYBER_ATK1,
        deathstate: S_CYBER_DIE1,
        deathsound: SFX_CYBDTH,
        speed: 16,
        radius: 40 * FRACUNIT,
        height: 110 * FRACUNIT,
        mass: 1000,
        activesound: SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        ..ZERO
    },
    // MT_PAIN
    MobjInfo {
        doomednum: 71,
        spawnstate: S_PAIN_STND,
        spawnhealth: 400,
        seestate: S_PAIN_RUN1,
        seesound: SFX_PESIT,
        reactiontime: 8,
        painstate: S_PAIN_PAIN,
        painchance: 128,
        painsound: SFX_PEPAIN,
        missilestate: S_PAIN_ATK1,
        deathstate: S_PAIN_DIE1,
        deathsound: SFX_PEDTH,
        speed: 8,
        radius: 31 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 400,
        activesound: SFX_DMACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY | MF_COUNTKILL,
        raisestate: S_PAIN_RAISE1,
        ..ZERO
    },
    // MT_WOLFSS
    MobjInfo {
        doomednum: 84,
        spawnstate: S_SSWV_STND,
        spawnhealth: 50,
        seestate: S_SSWV_RUN1,
        seesound: SFX_SSSIT,
        reactiontime: 8,
        painstate: S_SSWV_PAIN,
        painchance: 170,
        painsound: SFX_POPAIN,
        missilestate: S_SSWV_ATK1,
        deathstate: S_SSWV_DIE1,
        xdeathstate: S_SSWV_XDIE1,
        deathsound: SFX_SSDTH,
        speed: 8,
        radius: 20 * FRACUNIT,
        height: 56 * FRACUNIT,
        mass: 100,
        activesound: SFX_POSACT,
        flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL,
        raisestate: S_SSWV_RAISE1,
        ..ZERO
    },
    // MT_KEEN
    MobjInfo {
        doomednum: 72,
        spawnstate: S_KEENSTND,
        spawnhealth: 100,
        reactiontime: 8,
        painstate: S_KEENPAIN,
        painchance: 256,
        painsound: SFX_KEENPN,
        deathstate: S_COMMKEEN,
        deathsound: SFX_KEENDT,
        radius: 16 * FRACUNIT,
        height: 72 * FRACUNIT,
        mass: 10000000,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY | MF_SHOOTABLE | MF_COUNTKILL,
        ..ZERO
    },
    // MT_BOSSBRAIN
    MobjInfo {
        doomednum: 88,
        spawnstate: S_BRAIN,
        spawnhealth: 250,
        reactiontime: 8,
        painstate: S_BRAIN_PAIN,
        painchance: 255,
        painsound: SFX_BOSPN,
        deathstate: S_BRAIN_DIE1,
        deathsound: SFX_BOSDTH,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 10000000,
        flags: MF_SOLID | MF_SHOOTABLE,
        ..ZERO
    },
    // MT_BOSSSPIT
    MobjInfo {
        doomednum: 89,
        spawnstate: S_BRAINEYE,
        spawnhealth: 1000,
        seestate: S_BRAINEYESEE,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 32 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP | MF_NOSECTOR,
        ..ZERO
    },
    // MT_BOSSTARGET
    MobjInfo {
        doomednum: 87,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 32 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP | MF_NOSECTOR,
        ..ZERO
    },
    // MT_SPAWNSHOT
    MobjInfo {
        doomednum: -1,
        spawnstate: S_SPAWN1,
        spawnhealth: 1000,
        seesound: SFX_BOSPIT,
        reactiontime: 8,
        deathsound: SFX_FIRXPL,
        speed: 10 * FRACUNIT,
        radius: 6 * FRACUNIT,
        height: 32 * FRACUNIT,
        mass: 100,
        damage: 3,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY | MF_NOCLIP,
        ..ZERO
    },
    // MT_SPAWNFIRE
    MobjInfo {
        doomednum: -1,
        spawnstate: S_SPAWNFIRE1,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_BARREL
    MobjInfo {
        doomednum: 2035,
        spawnstate: S_BAR1,
        spawnhealth: 20,
        reactiontime: 8,
        deathstate: S_BEXP,
        deathsound: SFX_BAREXP,
        radius: 10 * FRACUNIT,
        height: 42 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SHOOTABLE | MF_NOBLOOD,
        ..ZERO
    },
    // MT_TROOPSHOT
    MobjInfo {
        doomednum: -1,
        spawnstate: S_TBALL1,
        spawnhealth: 1000,
        seesound: SFX_FIRSHT,
        reactiontime: 8,
        deathstate: S_TBALLX1,
        deathsound: SFX_FIRXPL,
        speed: 10 * FRACUNIT,
        radius: 6 * FRACUNIT,
        height: 8 * FRACUNIT,
        mass: 100,
        damage: 3,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_HEADSHOT
    MobjInfo {
        doomednum: -1,
        spawnstate: S_RBALL1,
        spawnhealth: 1000,
        seesound: SFX_FIRSHT,
        reactiontime: 8,
        deathstate: S_RBALLX1,
        deathsound: SFX_FIRXPL,
        speed: 10 * FRACUNIT,
        radius: 6 * FRACUNIT,
        height: 8 * FRACUNIT,
        mass: 100,
        damage: 5,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_ROCKET
    MobjInfo {
        doomednum: -1,
        spawnstate: S_ROCKET,
        spawnhealth: 1000,
        seesound: SFX_RLAUNC,
        reactiontime: 8,
        deathstate: S_EXPLODE1,
        deathsound: SFX_BAREXP,
        speed: 20 * FRACUNIT,
        radius: 11 * FRACUNIT,
        height: 8 * FRACUNIT,
        mass: 100,
        damage: 20,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_PLASMA
    MobjInfo {
        doomednum: -1,
        spawnstate: S_PLASBALL,
        spawnhealth: 1000,
        seesound: SFX_PLASMA,
        reactiontime: 8,
        deathstate: S_PLASEXP,
        deathsound: SFX_FIRXPL,
        speed: 25 * FRACUNIT,
        radius: 13 * FRACUNIT,
        height: 8 * FRACUNIT,
        mass: 100,
        damage: 5,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_BFG
    MobjInfo {
        doomednum: -1,
        spawnstate: S_BFGSHOT,
        spawnhealth: 1000,
        reactiontime: 8,
        deathstate: S_BFGLAND,
        deathsound: SFX_RXPLOD,
        speed: 25 * FRACUNIT,
        radius: 13 * FRACUNIT,
        height: 8 * FRACUNIT,
        mass: 100,
        damage: 100,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_ARACHPLAZ
    MobjInfo {
        doomednum: -1,
        spawnstate: S_ARACH_PLAZ,
        spawnhealth: 1000,
        seesound: SFX_PLASMA,
        reactiontime: 8,
        deathstate: S_ARACH_PLEX,
        deathsound: SFX_FIRXPL,
        speed: 25 * FRACUNIT,
        radius: 13 * FRACUNIT,
        height: 8 * FRACUNIT,
        mass: 100,
        damage: 5,
        flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_PUFF
    MobjInfo {
        doomednum: -1,
        spawnstate: S_PUFF1,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_BLOOD
    MobjInfo {
        doomednum: -1,
        spawnstate: S_BLOOD1,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP,
        ..ZERO
    },
    // MT_TFOG
    MobjInfo {
        doomednum: -1,
        spawnstate: S_TFOG,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_IFOG
    MobjInfo {
        doomednum: -1,
        spawnstate: S_IFOG,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_TELEPORTMAN
    MobjInfo {
        doomednum: 14,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP | MF_NOSECTOR,
        ..ZERO
    },
    // MT_EXTRABFG
    MobjInfo {
        doomednum: -1,
        spawnstate: S_BFGEXP,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC0
    MobjInfo {
        doomednum: 2018,
        spawnstate: S_ARM1,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC1
    MobjInfo {
        doomednum: 2019,
        spawnstate: S_ARM2,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC2
    MobjInfo {
        doomednum: 2014,
        spawnstate: S_BON1,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_COUNTITEM,
        ..ZERO
    },
    // MT_MISC3
    MobjInfo {
        doomednum: 2015,
        spawnstate: S_BON2,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_COUNTITEM,
        ..ZERO
    },
    // MT_MISC4
    MobjInfo {
        doomednum: 5,
        spawnstate: S_BKEY,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        ..ZERO
    },
    // MT_MISC5
    MobjInfo {
        doomednum: 13,
        spawnstate: S_RKEY,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        ..ZERO
    },
    // MT_MISC6
    MobjInfo {
        doomednum: 6,
        spawnstate: S_YKEY,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        ..ZERO
    },
    // MT_MISC7
    MobjInfo {
        doomednum: 39,
        spawnstate: S_YSKULL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        ..ZERO
    },
    // MT_MISC8
    MobjInfo {
        doomednum: 38,
        spawnstate: S_RSKULL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        ..ZERO
    },
    // MT_MISC9
    MobjInfo {
        doomednum: 40,
        spawnstate: S_BSKULL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_NOTDMATCH,
        ..ZERO
    },
    // MT_MISC10
    MobjInfo {
        doomednum: 2011,
        spawnstate: S_STIM,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC11
    MobjInfo {
        doomednum: 2012,
        spawnstate: S_MEDI,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC12
    MobjInfo {
        doomednum: 2013,
        spawnstate: S_SOUL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_COUNTITEM,
        ..ZERO
    },
    // MT_INV
    MobjInfo {
        doomednum: 2022,
        spawnstate: S_PINV,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_COUNTITEM,
        ..ZERO
    },
    // MT_MISC13
    MobjInfo {
        doomednum: 2023,
        spawnstate: S_PSTR,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_COUNTITEM,
        ..ZERO
    },
    // MT_INS
    MobjInfo {
        doomednum: 2024,
        spawnstate: S_PINS,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_COUNTITEM,
        ..ZERO
    },
    // MT_MISC14
    MobjInfo {
        doomednum: 2025,
        spawnstate: S_SUIT,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC15
    MobjInfo {
        doomednum: 2026,
        spawnstate: S_PMAP,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_COUNTITEM,
        ..ZERO
    },
    // MT_MISC16
    MobjInfo {
        doomednum: 2045,
        spawnstate: S_PVIS,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_COUNTITEM,
        ..ZERO
    },
    // MT_MEGA
    MobjInfo {
        doomednum: 83,
        spawnstate: S_MEGA,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL | MF_COUNTITEM,
        ..ZERO
    },
    // MT_CLIP
    MobjInfo {
        doomednum: 2007,
        spawnstate: S_CLIP,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC17
    MobjInfo {
        doomednum: 2048,
        spawnstate: S_AMMO,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC18
    MobjInfo {
        doomednum: 2010,
        spawnstate: S_ROCK,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC19
    MobjInfo {
        doomednum: 2046,
        spawnstate: S_BROK,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC20
    MobjInfo {
        doomednum: 2047,
        spawnstate: S_CELL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC21
    MobjInfo {
        doomednum: 17,
        spawnstate: S_CELP,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC22
    MobjInfo {
        doomednum: 2008,
        spawnstate: S_SHEL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC23
    MobjInfo {
        doomednum: 2049,
        spawnstate: S_SBOX,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC24
    MobjInfo {
        doomednum: 8,
        spawnstate: S_BPAK,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC25
    MobjInfo {
        doomednum: 2006,
        spawnstate: S_BFUG,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_CHAINGUN
    MobjInfo {
        doomednum: 2002,
        spawnstate: S_MGUN,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC26
    MobjInfo {
        doomednum: 2005,
        spawnstate: S_CSAW,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC27
    MobjInfo {
        doomednum: 2003,
        spawnstate: S_LAUN,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC28
    MobjInfo {
        doomednum: 2004,
        spawnstate: S_PLAS,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_SHOTGUN
    MobjInfo {
        doomednum: 2001,
        spawnstate: S_SHOT,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_SUPERSHOTGUN
    MobjInfo {
        doomednum: 82,
        spawnstate: S_SHOT2,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SPECIAL,
        ..ZERO
    },
    // MT_MISC29
    MobjInfo {
        doomednum: 85,
        spawnstate: S_TECHLAMP,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC30
    MobjInfo {
        doomednum: 86,
        spawnstate: S_TECH2LAMP,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC31
    MobjInfo {
        doomednum: 2028,
        spawnstate: S_COLU,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC32
    MobjInfo {
        doomednum: 30,
        spawnstate: S_TALLGRNCOL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC33
    MobjInfo {
        doomednum: 31,
        spawnstate: S_SHRTGRNCOL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC34
    MobjInfo {
        doomednum: 32,
        spawnstate: S_TALLREDCOL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC35
    MobjInfo {
        doomednum: 33,
        spawnstate: S_SHRTREDCOL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC36
    MobjInfo {
        doomednum: 37,
        spawnstate: S_SKULLCOL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC37
    MobjInfo {
        doomednum: 36,
        spawnstate: S_HEARTCOL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC38
    MobjInfo {
        doomednum: 41,
        spawnstate: S_EVILEYE,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC39
    MobjInfo {
        doomednum: 42,
        spawnstate: S_FLOATSKULL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC40
    MobjInfo {
        doomednum: 43,
        spawnstate: S_TORCHTREE,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC41
    MobjInfo {
        doomednum: 44,
        spawnstate: S_BLUETORCH,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC42
    MobjInfo {
        doomednum: 45,
        spawnstate: S_GREENTORCH,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC43
    MobjInfo {
        doomednum: 46,
        spawnstate: S_REDTORCH,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC44
    MobjInfo {
        doomednum: 55,
        spawnstate: S_BTORCHSHRT,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC45
    MobjInfo {
        doomednum: 56,
        spawnstate: S_GTORCHSHRT,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC46
    MobjInfo {
        doomednum: 57,
        spawnstate: S_RTORCHSHRT,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC47
    MobjInfo {
        doomednum: 47,
        spawnstate: S_STALAGTITE,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC48
    MobjInfo {
        doomednum: 48,
        spawnstate: S_TECHPILLAR,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC49
    MobjInfo {
        doomednum: 34,
        spawnstate: S_CANDLESTIK,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC50
    MobjInfo {
        doomednum: 35,
        spawnstate: S_CANDELABRA,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC51
    MobjInfo {
        doomednum: 49,
        spawnstate: S_BLOODYTWITCH,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 68 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC52
    MobjInfo {
        doomednum: 50,
        spawnstate: S_MEAT2,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 84 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC53
    MobjInfo {
        doomednum: 51,
        spawnstate: S_MEAT3,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 84 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC54
    MobjInfo {
        doomednum: 52,
        spawnstate: S_MEAT4,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 68 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC55
    MobjInfo {
        doomednum: 53,
        spawnstate: S_MEAT5,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 52 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC56
    MobjInfo {
        doomednum: 59,
        spawnstate: S_MEAT2,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 84 * FRACUNIT,
        mass: 100,
        flags: MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC57
    MobjInfo {
        doomednum: 60,
        spawnstate: S_MEAT4,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 68 * FRACUNIT,
        mass: 100,
        flags: MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC58
    MobjInfo {
        doomednum: 61,
        spawnstate: S_MEAT3,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 52 * FRACUNIT,
        mass: 100,
        flags: MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC59
    MobjInfo {
        doomednum: 62,
        spawnstate: S_MEAT5,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 52 * FRACUNIT,
        mass: 100,
        flags: MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC60
    MobjInfo {
        doomednum: 63,
        spawnstate: S_BLOODYTWITCH,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 68 * FRACUNIT,
        mass: 100,
        flags: MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC61
    MobjInfo {
        doomednum: 22,
        spawnstate: S_HEAD_DIE6,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC62
    MobjInfo {
        doomednum: 15,
        spawnstate: S_PLAY_DIE7,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC63
    MobjInfo {
        doomednum: 18,
        spawnstate: S_POSS_DIE5,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC64
    MobjInfo {
        doomednum: 21,
        spawnstate: S_SARG_DIE6,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC65
    MobjInfo {
        doomednum: 23,
        spawnstate: S_SKULL_DIE6,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC66
    MobjInfo {
        doomednum: 20,
        spawnstate: S_TROO_DIE5,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC67
    MobjInfo {
        doomednum: 19,
        spawnstate: S_SPOS_DIE5,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC68
    MobjInfo {
        doomednum: 10,
        spawnstate: S_PLAY_XDIE9,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC69
    MobjInfo {
        doomednum: 12,
        spawnstate: S_PLAY_XDIE9,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC70
    MobjInfo {
        doomednum: 28,
        spawnstate: S_HEADSONSTICK,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC71
    MobjInfo {
        doomednum: 24,
        spawnstate: S_GIBS,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        ..ZERO
    },
    // MT_MISC72
    MobjInfo {
        doomednum: 27,
        spawnstate: S_HEADONASTICK,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC73
    MobjInfo {
        doomednum: 29,
        spawnstate: S_HEADCANDLES,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC74
    MobjInfo {
        doomednum: 25,
        spawnstate: S_DEADSTICK,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC75
    MobjInfo {
        doomednum: 26,
        spawnstate: S_LIVESTICK,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC76
    MobjInfo {
        doomednum: 54,
        spawnstate: S_BIGTREE,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 32 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC77
    MobjInfo {
        doomednum: 70,
        spawnstate: S_BBAR1,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID,
        ..ZERO
    },
    // MT_MISC78
    MobjInfo {
        doomednum: 73,
        spawnstate: S_HANGNOGUTS,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 88 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC79
    MobjInfo {
        doomednum: 74,
        spawnstate: S_HANGBNOBRAIN,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 88 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC80
    MobjInfo {
        doomednum: 75,
        spawnstate: S_HANGTLOOKDN,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 64 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC81
    MobjInfo {
        doomednum: 76,
        spawnstate: S_HANGTSKULL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 64 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC82
    MobjInfo {
        doomednum: 77,
        spawnstate: S_HANGTLOOKUP,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 64 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC83
    MobjInfo {
        doomednum: 78,
        spawnstate: S_HANGTNOBRAIN,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 16 * FRACUNIT,
        height: 64 * FRACUNIT,
        mass: 100,
        flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY,
        ..ZERO
    },
    // MT_MISC84
    MobjInfo {
        doomednum: 79,
        spawnstate: S_COLONGIBS,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP,
        ..ZERO
    },
    // MT_MISC85
    MobjInfo {
        doomednum: 80,
        spawnstate: S_SMALLPOOL,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP,
        ..ZERO
    },
    // MT_MISC86
    MobjInfo {
        doomednum: 81,
        spawnstate: S_BRAINSTEM,
        spawnhealth: 1000,
        reactiontime: 8,
        radius: 20 * FRACUNIT,
        height: 16 * FRACUNIT,
        mass: 100,
        flags: MF_NOBLOCKMAP,
        ..ZERO
    },
];
