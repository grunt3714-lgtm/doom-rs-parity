//! Switches, and the lines that the player uses (`p_switch.c`).

use crate::{
    ceilings::CeilingKind,
    deh::Strings,
    floors::{FloorKind, StairKind},
    game::{Game, GameMode},
    level::ML_SECRET,
    plats::PlatKind,
    sounds::{SFX_SWTCHN, SFX_SWTCHX},
    spec::{Button, ButtonPart, DoorKind},
    stop::Stop,
    textures::Textures,
    thinker::ThinkerId,
    sound::SoundOrigin,
};

/// `BUTTONTIME`: how long a switch stays pressed.
const BUTTONTIME: i32 = 35;

/// `alphSwitchList`: the textures of a switch before and after, and since
/// which game they are there: 1 is the shareware, 3 is DOOM II.
#[rustfmt::skip]
pub(crate) const SWITCHES: [(&str, &str, i32); 40] = [
    ("SW1BRCOM", "SW2BRCOM", 1),
    ("SW1BRN1", "SW2BRN1", 1),
    ("SW1BRN2", "SW2BRN2", 1),
    ("SW1BRNGN", "SW2BRNGN", 1),
    ("SW1BROWN", "SW2BROWN", 1),
    ("SW1COMM", "SW2COMM", 1),
    ("SW1COMP", "SW2COMP", 1),
    ("SW1DIRT", "SW2DIRT", 1),
    ("SW1EXIT", "SW2EXIT", 1),
    ("SW1GRAY", "SW2GRAY", 1),
    ("SW1GRAY1", "SW2GRAY1", 1),
    ("SW1METAL", "SW2METAL", 1),
    ("SW1PIPE", "SW2PIPE", 1),
    ("SW1SLAD", "SW2SLAD", 1),
    ("SW1STARG", "SW2STARG", 1),
    ("SW1STON1", "SW2STON1", 1),
    ("SW1STON2", "SW2STON2", 1),
    ("SW1STONE", "SW2STONE", 1),
    ("SW1STRTN", "SW2STRTN", 1),
    ("SW1BLUE", "SW2BLUE", 2),
    ("SW1CMT", "SW2CMT", 2),
    ("SW1GARG", "SW2GARG", 2),
    ("SW1GSTON", "SW2GSTON", 2),
    ("SW1HOT", "SW2HOT", 2),
    ("SW1LION", "SW2LION", 2),
    ("SW1SATYR", "SW2SATYR", 2),
    ("SW1SKIN", "SW2SKIN", 2),
    ("SW1VINE", "SW2VINE", 2),
    ("SW1WOOD", "SW2WOOD", 2),
    ("SW1PANEL", "SW2PANEL", 3),
    ("SW1ROCK", "SW2ROCK", 3),
    ("SW1MET2", "SW2MET2", 3),
    ("SW1WDMET", "SW2WDMET", 3),
    ("SW1BRIK", "SW2BRIK", 3),
    ("SW1MOD1", "SW2MOD1", 3),
    ("SW1ZIM", "SW2ZIM", 3),
    ("SW1STON6", "SW2STON6", 3),
    ("SW1TEK", "SW2TEK", 3),
    ("SW1MARB", "SW2MARB", 3),
    ("SW1SKULL", "SW2SKULL", 3),
];

/// `P_InitSwitchList`: `switchlist`, the numbers of both textures of each
/// switch. A missing one is a fatal error.
pub(crate) fn init_switches(
    mode: GameMode,
    textures: &Textures,
    strings: &Strings,
) -> Result<Vec<i16>, String> {
    let episode = match mode {
        GameMode::Shareware => 1,
        GameMode::Registered | GameMode::Retail => 2,
        GameMode::Commercial => 3,
    };
    SWITCHES
        .iter()
        .filter(|&&(_, _, since)| since <= episode)
        .flat_map(|&(off, on, _)| [off, on])
        .map(|name| Ok(textures.num_for_name(strings.get(name).as_bytes())? as i16))
        .collect()
}

impl Game {
    /// `P_StartButton`: the switch turns back after a while.
    fn start_button(&mut self, line: usize, part: ButtonPart, texture: i16) -> Result<(), Stop> {
        if self.buttons.iter().flatten().any(|b| b.line == line) {
            return Ok(());
        }
        let slot = self.buttons.iter_mut().find(|b| b.is_none());
        let slot = slot.ok_or_else(|| "P_StartButton: no button slots left!".to_string())?;
        *slot = Some(Button {
            line,
            part,
            texture,
            timer: BUTTONTIME,
        });
        Ok(())
    }

    /// `P_ChangeSwitchTexture`: shows a switch pressed. If it works only once,
    /// its line has no special any more.
    pub(crate) fn change_switch_texture(&mut self, line: usize, again: bool) -> Result<(), Stop> {
        let ld = &mut self.level.lines[line];
        if !again {
            ld.special = 0;
        }
        // The special is gone already, so this sound is never heard.
        let sound = if ld.special == 11 {
            SFX_SWTCHX
        } else {
            SFX_SWTCHN
        };
        let side = &mut self.level.sides[ld.sidenum[0] as usize];
        let parts = [
            (ButtonPart::Top, &mut side.toptexture),
            (ButtonPart::Middle, &mut side.midtexture),
            (ButtonPart::Bottom, &mut side.bottomtexture),
        ];
        // The first texture in the list counts, not the first part.
        let place = |texture: i16| self.switches.iter().position(|&s| s == texture);
        let found = parts
            .into_iter()
            .filter_map(|(part, texture)| Some((place(*texture)?, part, texture)))
            .min_by_key(|&(place, ..)| place);
        let Some((place, part, texture)) = found else {
            return Ok(());
        };
        let before = std::mem::replace(texture, self.switches[place ^ 1]);

        // The sound comes from the first switch that is pressed, not from this
        // one.
        let first = self.buttons[0].map(|b| self.level.lines[b.line].frontsector);
        let origin = first.map_or(SoundOrigin::Nowhere, SoundOrigin::Sector);
        self.start_sound(origin, sound);
        if again {
            self.start_button(line, part, before)?;
        }
        Ok(())
    }

    /// `P_UseSpecialLine`: `thing` uses a line from this side. Whether it
    /// could.
    pub(crate) fn use_special_line(
        &mut self,
        thing: ThinkerId,
        line: usize,
        side: usize,
    ) -> Result<bool, Stop> {
        let ld = self.level.lines[line];
        if side == 1 && ld.special != 124 {
            return Ok(false);
        }
        // Monsters open doors, but no secret ones.
        if self.thinkers[thing].player.is_none()
            && (ld.flags & ML_SECRET != 0 || !matches!(ld.special, 1 | 32..=34))
        {
            return Ok(false);
        }

        // These change the switch even if nothing happens.
        match ld.special {
            1 | 26..=28 | 31..=34 | 117 | 118 => {
                self.vertical_door_line(line, thing)?;
                return Ok(true);
            }
            11 | 51 => {
                self.change_switch_texture(line, false)?;
                if ld.special == 11 {
                    self.exit_level();
                } else {
                    self.secret_exit_level();
                }
                return Ok(true);
            }
            138 | 139 => {
                self.light_turn_on(line, if ld.special == 138 { 255 } else { 35 });
                self.change_switch_texture(line, true)?;
                return Ok(true);
            }
            _ => {}
        }

        // Whether the switch works again, and whether something happened.
        let (again, done) = match ld.special {
            7 => (false, self.build_stairs(line, StairKind::Build8)),
            9 => (false, self.do_donut(line)),
            14 => (false, self.do_plat(line, PlatKind::RaiseAndChange(32))?),
            15 => (false, self.do_plat(line, PlatKind::RaiseAndChange(24))?),
            18 => (false, self.do_floor(line, FloorKind::RaiseToNearest)?),
            20 => (false, self.do_plat(line, PlatKind::RaiseToNearestAndChange)?),
            21 => (false, self.do_plat(line, PlatKind::DownWaitUpStay)?),
            23 => (false, self.do_floor(line, FloorKind::LowerToLowest)?),
            29 => (false, self.do_door(line, DoorKind::Normal)),
            41 => (false, self.do_ceiling(line, CeilingKind::LowerToFloor)),
            49 => (false, self.do_ceiling(line, CeilingKind::CrushAndRaise)),
            50 => (false, self.do_door(line, DoorKind::Close)),
            55 => (false, self.do_floor(line, FloorKind::RaiseCrush)?),
            71 => (false, self.do_floor(line, FloorKind::TurboLower)?),
            101 => (false, self.do_floor(line, FloorKind::Raise)?),
            102 => (false, self.do_floor(line, FloorKind::Lower)?),
            103 => (false, self.do_door(line, DoorKind::Open)),
            111 => (false, self.do_door(line, DoorKind::BlazeRaise)),
            112 => (false, self.do_door(line, DoorKind::BlazeOpen)),
            113 => (false, self.do_door(line, DoorKind::BlazeClose)),
            122 => (false, self.do_plat(line, PlatKind::BlazeDownWaitUpStay)?),
            127 => (false, self.build_stairs(line, StairKind::Turbo16)),
            131 => (false, self.do_floor(line, FloorKind::RaiseTurbo)?),
            133 | 135 | 137 => {
                let done = self.do_locked_door(line, DoorKind::BlazeOpen, thing);
                (false, done)
            }
            140 => (false, self.do_floor(line, FloorKind::Raise512)?),

            42 => (true, self.do_door(line, DoorKind::Close)),
            43 => (true, self.do_ceiling(line, CeilingKind::LowerToFloor)),
            45 => (true, self.do_floor(line, FloorKind::Lower)?),
            60 => (true, self.do_floor(line, FloorKind::LowerToLowest)?),
            61 => (true, self.do_door(line, DoorKind::Open)),
            62 => (true, self.do_plat(line, PlatKind::DownWaitUpStay)?),
            63 => (true, self.do_door(line, DoorKind::Normal)),
            64 => (true, self.do_floor(line, FloorKind::Raise)?),
            65 => (true, self.do_floor(line, FloorKind::RaiseCrush)?),
            66 => (true, self.do_plat(line, PlatKind::RaiseAndChange(24))?),
            67 => (true, self.do_plat(line, PlatKind::RaiseAndChange(32))?),
            68 => (true, self.do_plat(line, PlatKind::RaiseToNearestAndChange)?),
            69 => (true, self.do_floor(line, FloorKind::RaiseToNearest)?),
            70 => (true, self.do_floor(line, FloorKind::TurboLower)?),
            99 | 134 | 136 => {
                let done = self.do_locked_door(line, DoorKind::BlazeOpen, thing);
                (true, done)
            }
            114 => (true, self.do_door(line, DoorKind::BlazeRaise)),
            115 => (true, self.do_door(line, DoorKind::BlazeOpen)),
            116 => (true, self.do_door(line, DoorKind::BlazeClose)),
            123 => (true, self.do_plat(line, PlatKind::BlazeDownWaitUpStay)?),
            132 => (true, self.do_floor(line, FloorKind::RaiseTurbo)?),

            // Nothing to use.
            _ => return Ok(true),
        };
        if done {
            self.change_switch_texture(line, again)?;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    #[test]
    fn a_switch_is_pressed_once_or_turns_back() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        let id = g.player_mo();
        let (off, on) = (g.switches[4], g.switches[5]);
        let look = |g: &Game| (g.level.lines[0].special, g.level.sides[0].midtexture);
        g.level.sides[0].midtexture = off;

        // The back has no switch, and monsters do not use it.
        g.level.lines[0].special = 61;
        assert_eq!(g.use_special_line(id, 0, 1), Ok(false));
        let imp = g.spawn_mobj(0, 0, 0, crate::info::MT_TROOP);
        assert_eq!(g.use_special_line(imp, 0, 0), Ok(false));

        assert_eq!(g.use_special_line(id, 0, 0), Ok(true));
        assert_eq!(look(&g), (61, on));
        let button = g.buttons[0].unwrap();
        assert_eq!((button.texture, button.timer), (off, BUTTONTIME));
        // Nothing happens while the door moves.
        g.use_special_line(id, 0, 0).unwrap();
        assert_eq!((look(&g), g.buttons[1].is_none()), ((61, on), true));

        g.level.sectors[0].specialdata = None;
        g.level.lines[0].special = 103;
        g.use_special_line(id, 0, 0).unwrap();
        assert_eq!(look(&g), (0, off));
    }
}
