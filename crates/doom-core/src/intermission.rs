//! What comes after a level (`G_DoCompleted` and what follows it in
//! `g_game.c`): the statistics (`wi_stuff.c`) and the story texts
//! (`f_finale.c`): when the game goes on, and where. How they look is in
//! `stats_screen` and `finale`. The cast of monsters after the last text is in
//! `cast`.

use crate::{
    finale,
    game::{Game, GameAction, GameMode, GameState, BT_ATTACK, BT_USE, TICRATE},
    info::MF_SHADOW,
    sound::SoundOrigin,
    sounds::{
        MUS_BUNNY, MUS_DM2INT, MUS_INTER, MUS_READ_M, MUS_VICTOR, SFX_BAREXP, SFX_PISTOL,
        SFX_PLDETH, SFX_SGCOCK,
    },
    stats_screen::AnimState,
    stop::Stop,
};

/// `SHOWNEXTLOCDELAY`: seconds that the map with the next level stays.
const SHOWNEXTLOCDELAY: i32 = 4;

/// `TEXTSPEED` and `TEXTWAIT`: tics for each letter of a story, and after it.
pub(crate) const TEXTSPEED: i32 = 3;
const TEXTWAIT: i32 = 250;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Stage {
    /// The numbers of the last level.
    #[default]
    StatCount,
    /// The map with the next one.
    ShowNextLoc,
    /// Nothing new, for a moment.
    NoState,
}

/// `finalestage_t`: what the end of an episode shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinaleStage {
    Text,
    ArtScreen,
    Cast,
}

/// `wbstartstruct_t` and the variables of `wi_stuff.c`.
#[derive(Debug, Clone, Default)]
pub struct Intermission {
    /// The episode, the level that was left and the next one, counted from 0.
    /// DOOM II has no episodes.
    pub(crate) episode: Option<usize>,
    pub(crate) last: i32,
    pub(crate) next: i32,
    /// Whether the player has been in the secret level.
    pub(crate) didsecret: bool,
    pub(crate) stage: Stage,
    /// `bcnt`: tics since the start.
    pub(crate) tics: i32,
    /// `snl_pointeron`: whether the map shows where the player goes.
    pub(crate) pointer_on: bool,
    /// What moves on the map.
    pub(crate) anims: Vec<AnimState>,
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
    pub(crate) parts: [(i32, i32); 3],
    /// `cnt_time` and `cnt_par`, in seconds, and what they count up to.
    pub(crate) times: [(i32, i32); 2],
    /// The same for a game of more players, in place of `parts` and `times`.
    pub(crate) net: Option<NetStats>,
    /// `dofrags`: somebody killed somebody else, or died by an accident, in
    /// this level or in one before it.
    pub(crate) frags: bool,
}

/// The statistics of a game of more players.
#[derive(Debug, Clone, Default)]
pub struct NetStats {
    /// Each player's number, `cnt_kills`, `cnt_items`, `cnt_secret` and
    /// `cnt_frags`, and what they count up to.
    pub(crate) rows: Vec<(usize, [(i32, i32); 4])>,
}

impl NetStats {
    /// Counts on by `step` in one column, for all. Whether all are done.
    fn count_up(&mut self, column: usize, step: i32) -> bool {
        self.rows.iter_mut().fold(true, |done, (_, row)| count_up(&mut row[column], step) & done)
    }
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
        // It blinks before, and stays at the end.
        self.pointer_on |= stage == Stage::NoState;
    }

    /// `WI_updateStats`. Returns the sounds for it.
    fn count_stats(&mut self, commercial: bool) -> [Option<i32>; 2] {
        let mut sounds = [None; 2];
        if self.hurry && self.step != 10 {
            // All at once.
            self.hurry = false;
            self.parts.iter_mut().chain(&mut self.times).for_each(|n| n.0 = n.1);
            let rows = self.net.iter_mut().flat_map(|net| &mut net.rows);
            rows.flat_map(|(_, row)| row).for_each(|n| n.0 = n.1);
            self.step = 10;
            sounds[0] = Some(SFX_BAREXP);
        }
        let counts = matches!(self.step, 2 | 4 | 6 | 8);
        if counts && self.tics & 3 == 0 {
            sounds[0] = Some(SFX_PISTOL);
        }
        let done = match self.step {
            2 | 4 | 6 if self.net.is_some() => {
                let column = self.step / 2 - 1;
                self.net.as_mut().is_some_and(|net| net.count_up(column, 2))
            }
            2 | 4 | 6 => count_up(&mut self.parts[self.step / 2 - 1], 2),
            8 if self.net.is_some() => self.net.as_mut().is_some_and(|net| net.count_up(3, 1)),
            8 => {
                let [time, par] = &mut self.times;
                // Both go on until both are done.
                count_up(time, 3) & count_up(par, 3)
            }
            10 => {
                if self.hurry {
                    sounds[1] = Some(SFX_SGCOCK);
                    if commercial {
                        self.show(Stage::NoState, 10);
                    } else {
                        self.show(Stage::ShowNextLoc, SHOWNEXTLOCDELAY * TICRATE);
                    }
                }
                false
            }
            _ => {
                self.pause -= 1;
                if self.pause == 0 {
                    self.pause = TICRATE;
                }
                self.pause == TICRATE
            }
        };
        if counts && done {
            let frags = self.net.is_some() && self.step == 8;
            sounds[1] = Some(if frags { SFX_PLDETH } else { SFX_BAREXP });
        }
        self.step += usize::from(done);
        if done && self.step == 7 && self.net.is_some() && !self.frags {
            self.step = 9;
        }
        sounds
    }

    /// `WI_Ticker`, after the buttons. Returns the sounds for it.
    fn think(&mut self, commercial: bool) -> [Option<i32>; 2] {
        self.update_anims();
        if self.stage == Stage::StatCount {
            return self.count_stats(commercial);
        }
        self.count -= 1;
        if self.stage == Stage::ShowNextLoc {
            if self.count == 0 || self.hurry {
                self.show(Stage::NoState, 10);
            } else {
                self.pointer_on = self.count & 31 < 20;
            }
        }
        [None; 2]
    }

    /// Whether the next level can start.
    fn is_over(&self) -> bool {
        self.stage == Stage::NoState && self.count == 0
    }
}

impl Game {
    /// `G_PlayerFinishLevel`: powers and keys stay behind.
    fn player_finish_level(&mut self) {
        let mo = self.player_mo();
        self.thinkers[mo].flags &= !MF_SHADOW;
        let player = &mut self.players[self.who];
        player.powers = Default::default();
        player.cards = Default::default();
        player.extralight = 0;
        player.fixedcolormap = 0;
        player.damagecount = 0;
        player.bonuscount = 0;
    }

    /// `G_DoCompleted`: the level is over.
    pub(crate) fn do_completed(&mut self) -> Result<(), Stop> {
        self.action = GameAction::Nothing;
        for who in self.who_plays() {
            self.as_player(who, Game::player_finish_level);
        }
        if self.automap.active {
            self.stop_automap()?;
        }
        let commercial = self.mode == GameMode::Commercial;
        if !commercial && self.map == 8 {
            self.action = GameAction::Victory;
            return Ok(());
        }
        if !commercial && self.map == 9 {
            for player in &mut self.players {
                player.didsecret = true;
            }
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
        let p = &self.players[self.who];
        let percent = |count: i32, total: i32| {
            let total = if total == 0 { 1 } else { total };
            (-1, count.wrapping_mul(100) / total)
        };
        let net = self.netgame.then(|| {
            let row = |who: usize| {
                let p = &self.players[who];
                let others = self.who_plays().filter(|&i| i != who).map(|i| p.frags[i]);
                // `WI_fragSum`
                let frags = others.fold(0, i32::wrapping_add).wrapping_sub(p.frags[who]);
                let parts = [
                    percent(p.killcount, self.total_kills),
                    percent(p.itemcount, self.total_items),
                    percent(p.secretcount, self.total_secret),
                    (0, frags),
                ];
                (who, parts.map(|(_, end)| (0, end)))
            };
            NetStats {
                rows: self.who_plays().map(row).collect(),
            }
        });
        // The original adds to what the last level left here, 0 or 1.
        let rows = net.iter().flat_map(|net| &net.rows);
        let before = i32::from(self.intermission.as_ref().is_some_and(|i| i.frags));
        let frags = rows.fold(before, |sum, (_, row)| sum.wrapping_add(row[3].1)) != 0;
        // `WI_Start`
        let mut intermission = Intermission {
            episode: (!commercial).then_some(self.episode as usize - 1),
            last: self.map - 1,
            next: self.next_map - 1,
            didsecret: p.didsecret,
            stage: Stage::StatCount,
            tics: 0,
            // The original never turns it off for a new level.
            pointer_on: self.intermission.as_ref().is_some_and(|i| i.pointer_on),
            anims: Vec::new(),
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
            net,
            frags,
        };
        intermission.start_anims(&mut self.random);
        self.intermission = Some(intermission);
        self.gamestate = GameState::Intermission;
        self.view_active = false;
        Ok(())
    }

    /// `WI_Ticker`
    pub(crate) fn intermission_ticker(&mut self) {
        // `WI_checkForAccelerate`
        let mut pressed = false;
        for who in self.who_plays() {
            let player = &mut self.players[who];
            let buttons = player.cmd.buttons;
            let (attack, usage) = (buttons & BT_ATTACK != 0, buttons & BT_USE != 0);
            pressed |= (attack && !player.attackdown) || (usage && !player.usedown);
            (player.attackdown, player.usedown) = (attack, usage);
        }

        let commercial = self.mode == GameMode::Commercial;
        let Some(intermission) = &mut self.intermission else {
            return;
        };
        intermission.tics = intermission.tics.wrapping_add(1);
        intermission.hurry |= pressed;
        let stage = intermission.stage;
        let sounds = intermission.think(commercial);
        let shows_map = intermission.stage == Stage::ShowNextLoc && stage != Stage::ShowNextLoc;
        let is_over = intermission.is_over();
        if intermission.tics == 1 {
            self.change_music(if commercial { MUS_DM2INT } else { MUS_INTER }, true);
        }
        for sound in sounds.into_iter().flatten() {
            self.start_sound(SoundOrigin::Nowhere, sound);
        }
        if let Some(intermission) = self.intermission.as_mut().filter(|_| shows_map) {
            // Its random numbers come after the sound's.
            intermission.start_anims(&mut self.random);
        }
        if is_over {
            self.world_done();
        }
    }

    /// `G_WorldDone`: a story text comes before some levels of DOOM II.
    fn world_done(&mut self) {
        self.action = GameAction::WorldDone;
        self.players[self.who].didsecret |= self.secret_exit;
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
        self.load_level()?;
        self.view_active = true;
        Ok(())
    }

    /// `F_StartFinale`
    pub(crate) fn start_finale(&mut self) {
        self.action = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.view_active = false;
        self.automap.active = false;
        self.finale_stage = FinaleStage::Text;
        self.finalecount = 0;
        let commercial = self.mode == GameMode::Commercial;
        self.change_music(if commercial { MUS_READ_M } else { MUS_VICTOR }, true);
    }

    /// `F_Ticker`: in DOOM II a button ends the text, except after the last
    /// level, where the cast comes. The other games stay here for ever, with a
    /// picture after the text.
    pub(crate) fn finale_ticker(&mut self) {
        let commercial = self.mode == GameMode::Commercial;
        // Even the last command of a player who is gone counts.
        let pressed = self.players.iter().any(|p| p.cmd.buttons != 0);
        if commercial && self.finalecount > 50 && pressed {
            if self.map == 30 {
                self.start_cast();
            } else {
                self.action = GameAction::WorldDone;
            }
        }
        self.finalecount = self.finalecount.wrapping_add(1);
        if self.finale_stage == FinaleStage::Cast {
            self.cast_ticker();
        }
        if commercial || self.finale_stage != FinaleStage::Text {
            return;
        }
        if let Some((_, text)) = finale::story(self) {
            let letters = self.defs.strings.get(text).len() as i32;
            if self.finalecount > letters * TEXTSPEED + TEXTWAIT {
                self.finale_stage = FinaleStage::ArtScreen;
                self.finalecount = 0;
                self.force_wipe = true;
                if self.episode == 3 {
                    self.change_music(MUS_BUNNY, false);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::tests::{room, PLAYER},
        sound::tests::{playing, with_music},
        sounds::MUS_EVIL,
    };

    /// How many tics the numbers take, with a button in this one.
    fn tics(buttons_at: &[i32]) -> i32 {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        (g.total_kills, g.players[g.who].killcount) = (4, 2);
        g.leveltime = 100 * TICRATE;
        g.exit_level();
        g.do_completed().unwrap();
        assert_eq!((g.gamestate, g.next_map), (GameState::Intermission, 2));
        for tic in 1.. {
            g.players[g.who].cmd.buttons = if buttons_at.contains(&tic) { BT_USE } else { 0 };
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
        g.players[g.who].cards[1] = true;
        g.map = 8;
        g.do_completed().unwrap();
        assert_eq!((g.action, g.players[g.who].cards[1]), (GameAction::Victory, false));
        g.start_finale();
        g.players[g.who].cmd.buttons = BT_USE;
        (0..99).for_each(|_| g.finale_ticker());
        assert_eq!((g.gamestate, g.action), (GameState::Finale, GameAction::Nothing));
    }

    #[test]
    fn the_player_stays_on_the_map() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.do_completed().unwrap();
        assert!(!g.intermission.as_ref().unwrap().pointer_on);
        // The numbers at once, the map, the moment after it.
        for buttons in [0, BT_USE, 0, BT_USE, 0, BT_USE] {
            g.players[g.who].cmd.buttons = buttons;
            g.intermission_ticker();
        }
        // The original does not take it away before the next map.
        g.do_completed().unwrap();
        assert!(g.intermission.as_ref().unwrap().pointer_on);
    }

    #[test]
    fn the_column_of_frags_stays_for_the_next_levels() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        // Each accident is one frag less.
        let mut shown = |netgame, accidents| {
            g.netgame = netgame;
            g.players[0].frags[0] = accidents;
            g.do_completed().unwrap();
            g.intermission.as_ref().unwrap().frags
        };
        assert!(!shown(true, 0));
        assert!(shown(true, 2));
        assert!(shown(true, 0));
        // Also after a game of one player, which has no such column.
        assert!(shown(false, 0));
        assert!(shown(true, 0));
        // One accident takes away the 1 that was left.
        assert!(!shown(true, 1));
    }

    #[test]
    fn a_story_ends_with_a_picture() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.map = 8;
        g.start_finale();
        g.force_wipe = false;
        let letters = g.defs.strings.get(crate::strings::E1TEXT).len() as i32;
        let tics = (1..).find(|_| {
            assert!(!g.force_wipe);
            g.finale_ticker();
            g.finale_stage == FinaleStage::ArtScreen
        });
        assert!(g.force_wipe);
        assert_eq!(tics, Some(letters * TEXTSPEED + TEXTWAIT + 1));
    }

    #[test]
    fn the_endings_have_their_music() {
        let mut g = with_music("freedoom1");
        for (episode, picture) in [(1, (MUS_VICTOR, true)), (3, (MUS_BUNNY, false))] {
            (g.episode, g.map) = (episode, 8);
            g.start_finale();
            while g.finale_stage == FinaleStage::Text {
                assert_eq!(playing(&g), Some((MUS_VICTOR, true)));
                g.finale_ticker();
            }
            assert_eq!(playing(&g), Some(picture));
        }

        let mut g = with_music("freedoom2");
        g.map = 30;
        g.start_finale();
        g.players[g.who].cmd.buttons = BT_USE;
        while g.finale_stage == FinaleStage::Text {
            assert_eq!(playing(&g), Some((MUS_READ_M, true)));
            g.finale_ticker();
        }
        assert_eq!(playing(&g), Some((MUS_EVIL, true)));
    }

    #[test]
    fn secret_levels_lead_back() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        let mut next = |episode, map, secret| {
            (g.episode, g.map, g.secret_exit) = (episode, map, secret);
            g.do_completed().unwrap();
            g.next_map
        };
        assert_eq!([next(1, 3, true), next(1, 9, false), next(3, 9, false)], [9, 4, 7]);
        g.mode = GameMode::Commercial;
        let mut next = |map, secret| {
            (g.map, g.secret_exit) = (map, secret);
            g.do_completed().unwrap();
            g.next_map
        };
        assert_eq!([next(15, true), next(31, true)], [31, 32]);
        assert_eq!([next(32, false), next(7, false)], [16, 8]);
    }
}
