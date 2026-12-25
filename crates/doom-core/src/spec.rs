//! Special sectors and lines (`p_spec.c`): what they set going when a level
//! starts (`P_SpawnSpecials`, and the spawners in `p_lights.c` and
//! `p_doors.c`), and what they do in every tic.

use crate::{
    fixed::{Fixed, FRACUNIT},
    game::{Game, CF_GODMODE, TICRATE},
    items::PW_IRONFEET,
    sounds::SFX_SWTCHN,
    stop::Stop,
    thinker::Thinker,
    unported::SoundOrigin,
};

const STROBEBRIGHT: i32 = 5;
const FASTDARK: i32 = 15;
pub(crate) const SLOWDARK: i32 = 35;

const VDOORSPEED: Fixed = 2 * FRACUNIT;
const VDOORWAIT: i32 = 150;

/// The most scrolling walls (`MAXLINEANIMS`).
const MAXLINEANIMS: usize = 64;

/// `lightflash_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

/// `strobe_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

/// `glow_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    /// 1 is brighter, -1 darker.
    pub direction: i32,
}

/// `fireflicker_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

/// `vldoor_e`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorKind {
    Normal,
    Close30ThenOpen,
    Close,
    Open,
    RaiseIn5Mins,
    BlazeRaise,
    BlazeOpen,
    BlazeClose,
}

/// `vldoor_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Door {
    pub kind: DoorKind,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    /// 1 up, 0 waiting at the top, -1 down, 2 waiting to start.
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

/// `MAXBUTTONS`: the most switches that turn back at the same time.
pub const MAXBUTTONS: usize = 16;

/// `bwhere_e`: the part of a wall that a switch is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonPart {
    Top,
    Middle,
    Bottom,
}

/// `button_t`: a switch that turns back by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Button {
    pub line: usize,
    pub part: ButtonPart,
    /// The texture that comes back.
    pub texture: i16,
    pub timer: i32,
}

impl Game {
    /// `P_SpawnSpecials`. Too many scrolling walls are a fatal error.
    pub(crate) fn spawn_specials(&mut self) -> Result<(), String> {
        for sector in 0..self.level.sectors.len() {
            match self.level.sectors[sector].special {
                1 => self.spawn_light_flash(sector),
                2 => self.spawn_strobe(sector, FASTDARK, false),
                3 => self.spawn_strobe(sector, SLOWDARK, false),
                4 => {
                    self.spawn_strobe(sector, FASTDARK, false);
                    // It also hurts.
                    self.level.sectors[sector].special = 4;
                }
                8 => self.spawn_glow(sector),
                9 => self.total_secret += 1,
                10 => self.spawn_door(Door {
                    kind: DoorKind::Normal,
                    sector,
                    topheight: 0,
                    speed: VDOORSPEED,
                    direction: 0,
                    topwait: 0,
                    topcountdown: 30 * TICRATE,
                }),
                12 => self.spawn_strobe(sector, SLOWDARK, true),
                13 => self.spawn_strobe(sector, FASTDARK, true),
                14 => {
                    let ceiling = self.level.lowest_ceiling_surrounding(sector);
                    self.spawn_door(Door {
                        kind: DoorKind::RaiseIn5Mins,
                        sector,
                        topheight: ceiling.wrapping_sub(4 * FRACUNIT),
                        speed: VDOORSPEED,
                        direction: 2,
                        topwait: VDOORWAIT,
                        topcountdown: 5 * 60 * TICRATE,
                    });
                }
                17 => self.spawn_fire_flicker(sector),
                _ => {}
            }
        }
        let lines = self.level.lines.iter().enumerate();
        self.scrolling_lines = lines
            .filter(|(_, l)| l.special == 48)
            .map(|(i, _)| i)
            .collect();
        if self.scrolling_lines.len() > MAXLINEANIMS {
            return Err("Too many scrolling wall linedefs".into());
        }
        self.buttons = [None; MAXBUTTONS];
        Ok(())
    }

    /// `P_PlayerInSpecialSector`. A special that is not for the player is a
    /// fatal error.
    pub(crate) fn player_in_special_sector(&mut self, sector: usize) -> Result<(), Stop> {
        let mo = self.player_mo();
        if self.thinkers[mo].z != self.level.sectors[sector].floorheight {
            return Ok(());
        }
        let hurts_now = self.leveltime & 0x1f == 0;
        let suit = self.player.powers[PW_IRONFEET] != 0;
        match self.level.sectors[sector].special {
            special @ (5 | 7) => {
                if !suit && hurts_now {
                    let damage = if special == 5 { 10 } else { 5 };
                    self.damage_mobj(mo, None, None, damage)?;
                }
            }
            4 | 16 => {
                // Now and then the suit does not help.
                if (!suit || self.random.p_random() < 5) && hurts_now {
                    self.damage_mobj(mo, None, None, 20)?;
                }
            }
            9 => {
                self.player.secretcount += 1;
                self.level.sectors[sector].special = 0;
            }
            // The end of the first episode.
            11 => {
                self.player.cheats &= !CF_GODMODE;
                if hurts_now {
                    self.damage_mobj(mo, None, None, 20)?;
                }
                if self.player.health <= 10 {
                    self.exit_level();
                }
            }
            special => {
                let message = format!("P_PlayerInSpecialSector: unknown special {special}");
                return Err(Stop::Fatal(message));
            }
        }
        Ok(())
    }

    /// `P_UpdateSpecials`, without the time limit of deathmatch.
    pub(crate) fn update_specials(&mut self) {
        let (textures, flats) = (&mut self.texture_translation, &mut self.flat_translation);
        self.anims.update(self.leveltime, textures, flats);

        for &line in &self.scrolling_lines {
            let line = &self.level.lines[line];
            // It may have got another special since.
            if line.special == 48 {
                let side = &mut self.level.sides[line.sidenum[0] as usize];
                side.textureoffset = side.textureoffset.wrapping_add(FRACUNIT);
            }
        }

        for i in 0..MAXBUTTONS {
            let Some(button) = &mut self.buttons[i] else {
                continue;
            };
            button.timer = button.timer.wrapping_sub(1);
            if button.timer != 0 {
                continue;
            }
            let line = &self.level.lines[button.line];
            let side = &mut self.level.sides[line.sidenum[0] as usize];
            *match button.part {
                ButtonPart::Top => &mut side.toptexture,
                ButtonPart::Middle => &mut side.midtexture,
                ButtonPart::Bottom => &mut side.bottomtexture,
            } = button.texture;
            let origin = SoundOrigin::Sector(line.frontsector);
            self.buttons[i] = None;
            self.start_sound(origin, SFX_SWTCHN);
        }
    }

    /// The light of a sector and the least light around it, and its special
    /// is used up.
    fn take_light(&mut self, sector: usize) -> (i32, i32) {
        self.level.sectors[sector].special = 0;
        let max = self.level.sectors[sector].lightlevel.into();
        (max, self.level.min_surrounding_light(sector, max))
    }

    /// `P_SpawnLightFlash`
    fn spawn_light_flash(&mut self, sector: usize) {
        let (maxlight, minlight) = self.take_light(sector);
        let maxtime = 64;
        self.thinkers.add(Thinker::LightFlash(LightFlash {
            sector,
            count: (self.random.p_random() & maxtime) + 1,
            maxlight,
            minlight,
            maxtime,
            mintime: 7,
        }));
    }

    /// `P_SpawnStrobeFlash`
    pub(crate) fn spawn_strobe(&mut self, sector: usize, darktime: i32, in_sync: bool) {
        let (maxlight, minlight) = self.take_light(sector);
        let count = if in_sync {
            1
        } else {
            (self.random.p_random() & 7) + 1
        };
        self.thinkers.add(Thinker::Strobe(Strobe {
            sector,
            count,
            minlight: if minlight == maxlight { 0 } else { minlight },
            maxlight,
            darktime,
            brighttime: STROBEBRIGHT,
        }));
    }

    /// `P_SpawnGlowingLight`
    fn spawn_glow(&mut self, sector: usize) {
        let (maxlight, minlight) = self.take_light(sector);
        self.thinkers.add(Thinker::Glow(Glow {
            sector,
            minlight,
            maxlight,
            direction: -1,
        }));
    }

    /// `P_SpawnFireFlicker`
    fn spawn_fire_flicker(&mut self, sector: usize) {
        let (maxlight, minlight) = self.take_light(sector);
        self.thinkers.add(Thinker::FireFlicker(FireFlicker {
            sector,
            count: 4,
            maxlight,
            minlight: minlight + 16,
        }));
    }

    /// `P_SpawnDoorCloseIn30` and `P_SpawnDoorRaiseIn5Mins`
    fn spawn_door(&mut self, door: Door) {
        let sector = door.sector;
        let id = self.thinkers.add(Thinker::Door(door));
        let sector = &mut self.level.sectors[sector];
        sector.specialdata = Some(id);
        sector.special = 0;
    }
}
