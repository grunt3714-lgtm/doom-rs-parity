//! What comes after a level (`G_DoCompleted` and what follows it in
//! `g_game.c`): the statistics (`wi_stuff.c`) and the story texts
//! (`f_finale.c`), as far as they decide when the game goes on, and where, and
//! how they sound. How they look, and what comes after the last text, is not
//! ported yet.

use crate::{
    game::{Game, GameAction, GameMode, GameState, BT_ATTACK, BT_USE, TICRATE},
    info::MF_SHADOW,
    random::Random,
    sound::SoundOrigin,
    sounds::*,
    stop::Stop,
    strings::{E1TEXT, E2TEXT, E3TEXT, E4TEXT},
};

/// `SHOWNEXTLOCDELAY`: seconds that the map with the next level stays.
const SHOWNEXTLOCDELAY: i32 = 4;

/// `TEXTSPEED` and `TEXTWAIT`: tics for a letter of a story text, and after it.
const TEXTSPEED: usize = 3;
const TEXTWAIT: usize = 250;

/// `NUMANIMS` for the maps of the first three episodes, but only of the
/// pictures on them that start to move at a random time.
const RANDOM_ANIMS: [usize; 3] = [10, 0, 6];

/// `pars`: the seconds that the levels of the first three episodes should take.
const PARS: [[i32; 9]; 3] = [
    [30, 75, 120, 90, 165, 180, 180, 30, 165],
    [90, 90, 90, 120, 90, 360, 240, 30, 170],
    [90, 45, 90, 150, 90, 90, 165, 30, 135],
];

/// `cpars`: the same for DOOM II.
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
    240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30,
];

/// `stateenum_t`: what the screen between two levels shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// The numbers of the last level.
    StatCount,
    /// The map with the next one.
    ShowNextLoc,
    /// Nothing new, for a moment.
    NoState,
}

/// The variables of `wi_stuff.c` that measure time.
#[derive(Debug, Clone)]
pub struct Intermission {
    stage: Stage,
    /// `bcnt`: tics since the start.
    tics: i32,
    /// How many numbers the moving pictures take when a map is shown.
    random_anims: usize,
    /// `acceleratestage`: the player does not want to wait.
    hurry: bool,
    /// `cnt`: tics left of the stage.
    count: i32,
    /// `sp_state`: which number is counted. With odd ones nothing is.
    step: usize,
    /// `cnt_pause`: tics left of an odd step.
    pause: i32,
    /// `cnt_kills`, `cnt_items` and `cnt_secret`, in percent, and what they
    /// count up to.
    parts: [(i32, i32); 3],
    /// `cnt_time` and `cnt_par`, in seconds, and what they count up to.
    times: [(i32, i32); 2],
}

/// Counts on by `step`. Whether the number is at its end.
fn count_up((now, end): &mut (i32, i32), step: i32) -> bool {
    *now = (*now + step).min(*end);
    now == end
}

impl Intermission {
    fn show(&mut self, stage: Stage, count: i32) {
        self.stage = stage;
        self.hurry = false;
        self.count = count;
    }

    /// `WI_initAnimatedBack`, as far as others notice it.
    fn start_anims(&self, random: &mut Random) {
        (0..self.random_anims).for_each(|_| _ = random.m_random());
    }

    /// `WI_updateStats`. The sounds that are heard go to `sounds`.
    fn count_stats(&mut self, commercial: bool, random: &mut Random, sounds: &mut Vec<i32>) {
        if self.hurry && self.step != 10 {
            // All at once.
            self.hurry = false;
            self.parts.iter_mut().chain(&mut self.times).for_each(|n| n.0 = n.1);
            self.step = 10;
            sounds.push(SFX_BAREXP);
        }
        if matches!(self.step, 2 | 4 | 6 | 8) && self.tics & 3 == 0 {
            sounds.push(SFX_PISTOL);
        }
        let done = match self.step {
            2 | 4 | 6 => count_up(&mut self.parts[self.step / 2 - 1], 2),
            8 => {
                let [time, par] = &mut self.times;
                // Both go on until both are done.
                count_up(time, 3) & count_up(par, 3)
            }
            10 if self.hurry => {
                sounds.push(SFX_SGCOCK);
                if commercial {
                    self.show(Stage::NoState, 10);
                } else {
                    self.show(Stage::ShowNextLoc, SHOWNEXTLOCDELAY * TICRATE);
                    self.start_anims(random);
                }
                return;
            }
            10 => false,
            _ => {
                self.pause -= 1;
                if self.pause == 0 {
                    self.pause = TICRATE;
                }
                self.pause == TICRATE
            }
        };
        if done && self.step % 2 == 0 {
            sounds.push(SFX_BAREXP);
        }
        self.step += usize::from(done);
    }

    /// `WI_Ticker`, after the buttons. Whether the next level can start.
    fn think(&mut self, commercial: bool, random: &mut Random, sounds: &mut Vec<i32>) -> bool {
        if self.stage == Stage::StatCount {
            self.count_stats(commercial, random, sounds);
            return false;
        }
        self.count -= 1;
        if self.stage == Stage::ShowNextLoc {
            if self.count == 0 || self.hurry {
                self.show(Stage::NoState, 10);
            }
            return false;
        }
        self.count == 0
    }
}

impl Game {
    /// `G_PlayerFinishLevel`: powers and keys stay behind.
    fn player_finish_level(&mut self) {
        let mo = self.player_mo();
        self.thinkers[mo].flags &= !MF_SHADOW;
        let player = &mut self.player;
        player.powers = Default::default();
        player.cards = Default::default();
        player.extralight = 0;
        player.fixedcolormap = 0;
        player.damagecount = 0;
        player.bonuscount = 0;
    }

    /// `G_DoCompleted`: the level is over.
    pub(crate) fn do_completed(&mut self) {
        self.action = GameAction::Nothing;
        self.player_finish_level();
        let commercial = self.mode == GameMode::Commercial;
        if !commercial && self.map == 8 {
            self.action = GameAction::Victory;
            return;
        }

        self.next_map = match (commercial, self.secret_exit, self.map) {
            (true, true, 15) => 31,
            (true, true, 31) => 32,
            // There is no way from here. It is the same as the last time.
            (true, true, _) => self.next_map,
            (true, false, 31 | 32) => 16,
            // Back from the secret level.
            (false, false, 9) => match self.episode {
                1 => 4,
                2 => 6,
                3 => 7,
                4 => 3,
                _ => self.next_map,
            },
            (false, true, _) => 9,
            (_, false, map) => map + 1,
        };
        let par = |list: &[i32], n: i32| {
            let par = usize::try_from(n).ok().and_then(|n| list.get(n));
            par.copied().unwrap_or(0)
        };
        let par = match (commercial, self.episode) {
            (true, _) => par(&CPARS, self.map - 1),
            (false, episode @ 1..=3) => par(&PARS[episode as usize - 1], self.map - 1),
            // The fourth episode has none, and gets the wrong ones.
            _ => par(&CPARS, self.map),
        };
        let p = &self.player;
        let percent = |count: i32, total: i32| {
            let total = if total == 0 { 1 } else { total };
            (-1, count.wrapping_mul(100) / total)
        };
        // `WI_Start`
        let map = usize::try_from(self.episode - 1).ok().filter(|_| !commercial);
        let intermission = Intermission {
            stage: Stage::StatCount,
            tics: 0,
            random_anims: map.and_then(|map| RANDOM_ANIMS.get(map)).copied().unwrap_or(0),
            hurry: false,
            count: 0,
            step: 1,
            pause: TICRATE,
            parts: [
                percent(p.killcount, self.total_kills),
                percent(p.itemcount, self.total_items),
                percent(p.secretcount, self.total_secret),
            ],
            times: [(-1, self.leveltime / TICRATE), (-1, par)],
        };
        intermission.start_anims(&mut self.random);
        self.intermission = Some(intermission);
        self.gamestate = GameState::Intermission;
    }

    /// `WI_Ticker`
    pub(crate) fn intermission_ticker(&mut self) {
        let commercial = self.mode == GameMode::Commercial;
        if let Some(intermission) = &mut self.intermission {
            intermission.tics = intermission.tics.wrapping_add(1);
            if intermission.tics == 1 {
                self.change_music(if commercial { MUS_DM2INT } else { MUS_INTER }, true);
            }
        }

        // `WI_checkForAccelerate`
        let player = &mut self.player;
        let buttons = player.cmd.buttons;
        let (attack, usage) = (buttons & BT_ATTACK != 0, buttons & BT_USE != 0);
        let pressed = (attack && !player.attackdown) || (usage && !player.usedown);
        (player.attackdown, player.usedown) = (attack, usage);

        let mut sounds = Vec::new();
        if let Some(intermission) = &mut self.intermission {
            intermission.hurry |= pressed;
            if intermission.think(commercial, &mut self.random, &mut sounds) {
                self.world_done();
            }
        }
        for sound in sounds {
            self.start_sound(SoundOrigin::Nowhere, sound);
        }
    }

    /// `G_WorldDone`: a story text comes before some levels of DOOM II.
    fn world_done(&mut self) {
        self.action = GameAction::WorldDone;
        let has_text = match self.map {
            6 | 11 | 20 | 30 => true,
            15 | 31 => self.secret_exit,
            _ => false,
        };
        if self.mode == GameMode::Commercial && has_text {
            self.start_finale();
        }
    }

    /// `G_DoWorldDone`: the next level.
    pub(crate) fn do_world_done(&mut self) -> Result<(), Stop> {
        self.map = self.next_map;
        self.load_level()
    }

    /// `F_StartFinale`
    pub(crate) fn start_finale(&mut self) {
        self.action = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        let commercial = self.mode == GameMode::Commercial;
        self.change_music(if commercial { MUS_READ_M } else { MUS_VICTOR }, true);
        self.finalecount = 0;
    }

    /// `F_Ticker`: in DOOM II a button ends the text, except after the last
    /// level, where the cast comes. The other games stay here for ever.
    pub(crate) fn finale_ticker(&mut self) {
        let skips = self.finalecount > 50 && self.player.cmd.buttons != 0;
        let commercial = self.mode == GameMode::Commercial;
        if commercial && skips {
            if self.map == 30 {
                self.text_over = true;
            } else {
                self.action = GameAction::WorldDone;
            }
        }
        self.finalecount = self.finalecount.wrapping_add(1);

        if !commercial {
            let text = match self.episode {
                1 => E1TEXT,
                2 => E2TEXT,
                3 => E3TEXT,
                _ => E4TEXT,
            };
            let tics = self.defs.strings.get(text).len() * TEXTSPEED + TEXTWAIT;
            self.text_over |= self.finalecount as usize > tics;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    /// How many tics the numbers take, with a button in this one.
    fn tics(buttons_at: &[i32]) -> i32 {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        (g.total_kills, g.player.killcount) = (4, 2);
        g.leveltime = 100 * TICRATE;
        g.exit_level();
        g.do_completed();
        assert_eq!((g.gamestate, g.next_map), (GameState::Intermission, 2));
        for tic in 1.. {
            g.player.cmd.buttons = if buttons_at.contains(&tic) { BT_USE } else { 0 };
            g.intermission_ticker();
            if g.action == GameAction::WorldDone {
                return tic;
            }
            if tic > 5000 {
                break;
            }
        }
        0
    }

    #[test]
    fn nothing_goes_on_without_a_button() {
        assert_eq!(tics(&[]), 0);
        // The numbers at once, the map, the moment after it.
        assert_eq!(tics(&[5, 7, 9]), 9 + 10);
        assert_eq!(tics(&[5, 7]), 7 + SHOWNEXTLOCDELAY * TICRATE + 10);
        // Pauses, 50% by 2, two that are 0, and 100 seconds by 3.
        let counted = 4 * TICRATE + 26 + 1 + 1 + 34;
        assert_eq!(tics(&[counted, counted + 2]), counted + 2 + 10 + 140);
    }

    #[test]
    fn the_last_level_of_an_episode_ends_in_the_finale() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.player.cards[1] = true;
        g.map = 8;
        g.do_completed();
        assert_eq!((g.action, g.player.cards[1]), (GameAction::Victory, false));
        g.start_finale();
        g.player.cmd.buttons = BT_USE;
        (0..99).for_each(|_| g.finale_ticker());
        assert_eq!((g.gamestate, g.action), (GameState::Finale, GameAction::Nothing));
    }

    #[test]
    fn secret_levels_lead_back() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        let mut next = |episode, map, secret| {
            (g.episode, g.map, g.secret_exit) = (episode, map, secret);
            g.do_completed();
            g.next_map
        };
        assert_eq!([next(1, 3, true), next(1, 9, false), next(3, 9, false)], [9, 4, 7]);
        g.mode = GameMode::Commercial;
        let mut next = |map, secret| {
            (g.map, g.secret_exit) = (map, secret);
            g.do_completed();
            g.next_map
        };
        assert_eq!([next(15, true), next(31, true)], [31, 32]);
        assert_eq!([next(32, false), next(7, false)], [16, 8]);
    }
}
