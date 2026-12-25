//! The cast of monsters after the last level of DOOM II (`F_StartCast` and
//! what follows it in `f_finale.c`).

use crate::{
    game::{Game, GameState},
    info::*,
    intermission::FinaleStage,
    messages::Font,
    render::Renderer,
    sound::SoundOrigin,
    sounds::*,
    strings::*,
    video::{self, Patch, WIDTH},
};

/// `castorder`
const CAST: [(&str, usize); 17] = [
    (CC_ZOMBIE, MT_POSSESSED),
    (CC_SHOTGUN, MT_SHOTGUY),
    (CC_HEAVY, MT_CHAINGUY),
    (CC_IMP, MT_TROOP),
    (CC_DEMON, MT_SERGEANT),
    (CC_LOST, MT_SKULL),
    (CC_CACO, MT_HEAD),
    (CC_HELL, MT_KNIGHT),
    (CC_BARON, MT_BRUISER),
    (CC_ARACH, MT_BABY),
    (CC_PAIN, MT_PAIN),
    (CC_REVEN, MT_UNDEAD),
    (CC_MANCU, MT_FATSO),
    (CC_ARCH, MT_VILE),
    (CC_SPIDER, MT_SPIDER),
    (CC_CYBER, MT_CYBORG),
    (CC_HERO, MT_PLAYER),
];

/// The row of the names, and where the monsters stand.
const NAME_Y: i32 = 180;
const FLOOR_Y: i32 = 170;
const MIDDLE: i32 = WIDTH as i32 / 2;

/// The variables of the cast.
#[derive(Debug, Clone, Default)]
pub struct Cast {
    /// `castnum`: who is shown.
    number: usize,
    /// `caststate`, and `casttics`: what is left of it.
    state: i32,
    tics: i32,
    /// `castdeath`: it was shot.
    dying: bool,
    /// `castframes`: states since it came, or since the last attack.
    frames: i32,
    /// `castonmelee`: the next attack is one for short distances.
    melee: bool,
    attacking: bool,
}

/// The sound that a state starts with ("sound hacks").
fn sound_of(state: i32) -> Option<i32> {
    Some(match state {
        S_PLAY_ATK1 => SFX_DSHTGN,
        S_POSS_ATK2 => SFX_PISTOL,
        S_SPOS_ATK2 | S_CPOS_ATK2 | S_CPOS_ATK3 | S_CPOS_ATK4 | S_SPID_ATK2 | S_SPID_ATK3 => {
            SFX_SHOTGN
        }
        S_VILE_ATK2 => SFX_VILATK,
        S_SKEL_FIST2 => SFX_SKESWG,
        S_SKEL_FIST4 => SFX_SKEPCH,
        S_SKEL_MISS2 => SFX_SKEATK,
        S_FATT_ATK2 | S_FATT_ATK5 | S_FATT_ATK8 | S_BOSS_ATK2 | S_BOS2_ATK2 | S_HEAD_ATK2 => {
            SFX_FIRSHT
        }
        S_TROO_ATK3 => SFX_CLAW,
        S_SARG_ATK2 => SFX_SGTATK,
        S_SKULL_ATK2 | S_PAIN_ATK3 => SFX_SKLATK,
        S_BSPI_ATK2 => SFX_PLASMA,
        S_CYBER_ATK2 | S_CYBER_ATK4 | S_CYBER_ATK6 => SFX_RLAUNC,
        _ => return None,
    })
}

impl Game {
    /// `F_StartCast`
    pub(crate) fn start_cast(&mut self) {
        self.force_wipe = true;
        self.finale_stage = FinaleStage::Cast;
        self.cast = Cast::default();
        self.set_cast_state(self.cast_info().seestate);
        self.change_music(MUS_EVIL, true);
    }

    /// Who is shown.
    fn cast_info(&self) -> MobjInfo {
        self.defs.mobjinfo[CAST[self.cast.number].1]
    }

    fn set_cast_state(&mut self, state: i32) {
        self.cast.state = state;
        self.cast.tics = self.defs.states[state as usize].tics;
    }

    fn cast_sound(&mut self, sound: i32) {
        if sound != SFX_NONE {
            self.start_sound(SoundOrigin::Nowhere, sound);
        }
    }

    /// `F_CastTicker`
    pub(crate) fn cast_ticker(&mut self) {
        self.cast.tics -= 1;
        if self.cast.tics > 0 {
            return;
        }
        let old = self.defs.states[self.cast.state as usize];
        // The player's attack is only one state long.
        let mut stop = false;
        if old.tics == -1 || old.nextstate == S_NULL {
            self.cast.number = (self.cast.number + 1) % CAST.len();
            self.cast.dying = false;
            self.cast.frames = 0;
            let info = self.cast_info();
            self.cast_sound(info.seesound);
            self.cast.state = info.seestate;
        } else if self.cast.state == S_PLAY_ATK1 {
            stop = true;
        } else {
            self.cast.state = old.nextstate;
            self.cast.frames += 1;
            self.cast_sound(sound_of(old.nextstate).unwrap_or(SFX_NONE));
        }

        let info = self.cast_info();
        let cast = &mut self.cast;
        if !stop && cast.frames == 12 {
            cast.attacking = true;
            let attack = |melee| if melee { info.meleestate } else { info.missilestate };
            cast.state = attack(cast.melee);
            cast.melee = !cast.melee;
            if cast.state == S_NULL {
                // It has only the other one.
                cast.state = attack(cast.melee);
            }
        }
        stop |= cast.attacking && (cast.frames == 24 || cast.state == info.seestate);
        if stop {
            cast.attacking = false;
            cast.frames = 0;
            cast.state = info.seestate;
        }
        self.set_cast_state(self.cast.state);
        if self.cast.tics == -1 {
            self.cast.tics = 15;
        }
    }

    /// `F_Responder`, for a key that goes down: in the cast it kills who is
    /// shown. Whether the key was for that.
    pub(crate) fn finale_responder(&mut self) -> bool {
        if self.gamestate != GameState::Finale || self.finale_stage != FinaleStage::Cast {
            return false;
        }
        if !self.cast.dying {
            let info = self.cast_info();
            self.cast.dying = true;
            self.cast.frames = 0;
            self.cast.attacking = false;
            self.set_cast_state(info.deathstate);
            self.cast_sound(info.deathsound);
        }
        true
    }
}

/// `F_CastDrawer`
pub(crate) fn draw(
    game: &Game,
    font: &Font,
    renderer: &Renderer,
    screen: &mut [u8],
) -> Result<(), String> {
    let (wad, strings) = (&game.wad, &game.defs.strings);
    let back = wad.lump_by_name(strings.get("BOSSBACK"))?;
    video::draw_patch(screen, 0, 0, Patch::new(back))?;

    // `F_CastPrint`
    let name = strings.get(CAST[game.cast.number].0);
    let letters = name.bytes().map(|letter| font.glyph(wad, letter));
    let letters = letters.collect::<Result<Vec<_>, _>>()?;
    let width_of = |letter: &Option<Patch>| letter.map_or(4, Patch::width);
    let mut x = MIDDLE - letters.iter().map(width_of).sum::<i32>() / 2;
    for letter in &letters {
        if let Some(patch) = *letter {
            video::draw_patch(screen, x, NAME_Y, patch)?;
        }
        x += width_of(letter);
    }

    let state = &game.defs.states[game.cast.state as usize];
    let (patch, flip) = renderer.front_picture(wad, state.sprite, state.frame)?;
    if flip {
        video::draw_patch_flipped(screen, MIDDLE, FLOOR_Y, patch)
    } else {
        video::draw_patch(screen, MIDDLE, FLOOR_Y, patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::tests::{room, PLAYER},
        sound::tests::asked_for,
    };

    /// The cast has just started.
    fn cast() -> Game {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.gamestate = GameState::Finale;
        assert!(!g.finale_responder());
        g.start_cast();
        g
    }

    /// Goes on until the state is this one. How many states that took.
    fn wait_for(g: &mut Game, state: i32) -> usize {
        let mut states = 0;
        while g.cast.state != state {
            let last = g.cast.state;
            g.cast_ticker();
            states += usize::from(g.cast.state != last);
            assert!(states < 200, "{state} does not come");
        }
        states
    }

    #[test]
    fn a_monster_attacks_and_goes_on_walking() {
        let mut g = cast();
        assert!(g.force_wipe);
        // The zombie has no attack for short distances. The other one comes
        // in place of the twelfth step.
        assert_eq!(wait_for(&mut g, S_POSS_ATK1), 12);
        assert!(g.cast.attacking && g.cast.melee);
        assert_eq!(wait_for(&mut g, S_POSS_RUN1), 3);
        assert_eq!((g.cast.attacking, g.cast.frames), (false, 0));
        wait_for(&mut g, S_POSS_ATK1);
        assert!(!g.cast.melee);
    }

    #[test]
    fn a_key_brings_the_next_one_and_the_last_is_the_player() {
        let mut g = cast();
        for number in 1..=CAST.len() {
            assert!(g.finale_responder());
            let dying = g.cast.state;
            // A second shot changes nothing.
            g.cast_ticker();
            let look = |g: &Game| (g.cast.state, g.cast.tics);
            let before = look(&g);
            assert!(g.finale_responder() && look(&g) == before && g.cast.dying);
            assert_eq!(dying, g.cast_info().deathstate);
            while g.cast.dying {
                g.cast_ticker();
            }
            assert_eq!(g.cast.number, number % CAST.len());
            assert_eq!(g.cast.state, g.cast_info().seestate);
        }
    }

    #[test]
    fn the_player_shoots_once() {
        let mut g = cast();
        g.cast.number = CAST.len() - 1;
        g.set_cast_state(S_PLAY_RUN1);
        wait_for(&mut g, S_PLAY_ATK1);
        assert_eq!(wait_for(&mut g, S_PLAY_RUN1), 1);
        assert!(!g.cast.attacking);
    }

    /// What the original plays in the cast of Freedoom 2 with a shot every 200
    /// tics: the sounds, and how many tics after the shot they come.
    const SOUNDS: [&str; CAST.len() + 1] = [
        " pistol 57 131",
        " podth1 0 posit2 34 shotgn 80 146",
        " podth2 0 posit2 34 shotgn 80 84 88 89 93 97 98 102 106 107 111 115 161 165 169 170 174 \
         178 179 183 187 188 192 196",
        " podth2 0 bgsit1 44 claw 96 154",
        " bgdth1 0 sgtsit 42 sgtatk 74 122 170",
        " sgtdth 0 sklatk 124",
        " firxpl 0 cacsit 35 firsht 76 127 178",
        " cacdth 0 kntsit 54 firsht 98 158",
        " kntdth 0 brssit 62 firsht 106 166",
        " brsdth 0 bspsit 62 plasma 135 144 153 162",
        " bspdth 0 pesit 69 sklatk 115 167",
        " pedth 0 skesit 47 skeatk 72 skeswg 127 skepch 139 skeatk 170",
        " skedth 0 mansit 49 firsht 117 137 157",
        " mandth 0 vilsit 68 vilatk 93",
        " vildth 0 spisit 73 shotgn 129 133 138 142 147 151 156 160",
        " spidth 0 cybsit 144 rlaunc 186",
        // The player shoots without a sound.
        " cybdth 0",
        " pldeth 0 posit1 74 pistol 132",
    ];

    #[test]
    fn they_come_shoot_and_die_with_their_sounds() {
        let mut g = cast();
        // The music is not in the data either.
        assert_eq!(asked_for(&mut g), None);
        for (shots, sounds) in SOUNDS.iter().enumerate() {
            let (mut heard, mut last) = (String::new(), String::new());
            for tic in 0..200 {
                let mut listen = |g: &mut Game| {
                    let Some(sound) = asked_for(g) else { return };
                    if sound != last {
                        heard += &format!(" {sound}");
                        last = sound;
                    }
                    heard += &format!(" {tic}");
                };
                if tic == 0 && shots > 0 {
                    assert!(g.finale_responder());
                    listen(&mut g);
                }
                g.cast_ticker();
                listen(&mut g);
            }
            assert_eq!(heard, *sounds, "after {shots} shots");
        }
    }
}
