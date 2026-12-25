//! What happens in a tic: `G_Ticker` and demo playback (`g_game.c`),
//! `P_Ticker` and the thinkers (`p_tick.c`).

use crate::{
    game::{Game, GameAction, GameState, PlayerState, TicCmd, BTS_PAUSE, BTS_SAVEGAME, MAXPLAYERS},
    game::{BTS_SAVEMASK, BTS_SAVESHIFT, BT_SPECIAL, BT_SPECIALMASK},
    stop::Stop,
    strings::{HUSTR_PLRBROWN, HUSTR_PLRGREEN, HUSTR_PLRINDIGO, HUSTR_PLRRED},
    thinker::{Thinker, ThinkerId},
};

/// `TURBOTHRESHOLD`: nobody runs faster than this without a cheat.
const TURBOTHRESHOLD: i8 = 0x32;

/// `player_names`
const PLAYER_NAMES: [&str; MAXPLAYERS] =
    [HUSTR_PLRGREEN, HUSTR_PLRINDIGO, HUSTR_PLRBROWN, HUSTR_PLRRED];

/// `DEMOMARKER`: ends a demo.
const DEMOMARKER: u8 = 0x80;

/// The versions of DOOM whose demos are played: 1.9, and "1.91", which stands
/// for 1.9 with finer turns.
const VERSION_19: u8 = 109;
const VERSION_191: u8 = 111;

/// Where a demo comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DemoSource {
    /// A part of the game data.
    Lump(String),
    /// A file of its own.
    File(Vec<u8>),
}

impl Default for DemoSource {
    fn default() -> DemoSource {
        DemoSource::Lump(String::new())
    }
}

/// A demo that is being played.
#[derive(Debug, Clone)]
pub struct Demo {
    data: Vec<u8>,
    /// `demo_p`
    at: usize,
    longtics: bool,
}

impl Demo {
    /// The next byte. After the end of the data there are zeros, as there are
    /// in the reference (`docs/FORMAT.md`).
    fn byte(&mut self) -> u8 {
        let byte = self.data.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        byte
    }

    /// `G_ReadDemoTiccmd`, or `None` at the end.
    fn read(&mut self) -> Option<TicCmd> {
        if self.data.get(self.at) == Some(&DEMOMARKER) {
            return None;
        }
        let forwardmove = self.byte() as i8;
        let sidemove = self.byte() as i8;
        let low = if self.longtics { self.byte() } else { 0 };
        let angleturn = i16::from_le_bytes([low, self.byte()]);
        Some(TicCmd {
            forwardmove,
            sidemove,
            angleturn,
            buttons: self.byte(),
        })
    }
}

impl Game {
    /// Plays a demo given with `-playdemo` (`singledemo`): the game quits when
    /// it ends.
    pub fn play_demo(&mut self, data: Vec<u8>) -> Result<(), Stop> {
        self.single_demo = true;
        self.next_demo = DemoSource::File(data);
        self.do_play_demo()
    }

    /// `G_DeferedPlayDemo`, for a demo in the game data.
    pub(crate) fn defer_demo(&mut self, name: &str) {
        let name = self.defs.strings.get(name).to_owned();
        self.next_demo = DemoSource::Lump(name);
        self.action = GameAction::PlayDemo;
    }

    /// `G_DoPlayDemo`
    fn do_play_demo(&mut self) -> Result<(), Stop> {
        let (data, is_file) = match &mut self.next_demo {
            DemoSource::File(data) => (std::mem::take(data), true),
            DemoSource::Lump(name) => {
                (self.wad.lump_by_name(name)?.bytes().to_vec(), false)
            }
        };
        self.action = GameAction::Nothing;
        let mut demo = Demo {
            data,
            at: 0,
            longtics: false,
        };
        let version = demo.byte();
        match version {
            VERSION_19 => {}
            // Not in the game data (`D_NonVanillaPlayback`).
            VERSION_191 if is_file => demo.longtics = true,
            _ => {
                let versions = format!("(read {version}, should be {VERSION_19})");
                let message = "Demo is from a different game version!";
                return Err(Stop::Fatal(format!("{message} {versions}")));
            }
        }
        let [skill, episode, map] = [(); 3].map(|()| i32::from(demo.byte()));
        let deathmatch = demo.byte() != 0;
        self.respawn = demo.byte() != 0;
        self.fast = demo.byte() != 0;
        self.nomonsters = demo.byte() != 0;
        let consoleplayer = usize::from(demo.byte());
        let in_game = [(); MAXPLAYERS].map(|()| demo.byte() != 0);
        if deathmatch {
            return Stop::unported("a demo of a deathmatch");
        }
        if !in_game.get(consoleplayer).is_some_and(|&plays| plays) {
            return Stop::unported("a demo by somebody who does not play");
        }
        self.in_game = in_game;
        self.netgame |= in_game[1];
        (self.console, self.who) = (consoleplayer, consoleplayer);
        self.init_new(skill, episode, map)?;
        self.usergame = false;
        self.demo = Some(demo);
        Ok(())
    }

    /// How the original ends when the game stops with `stop`. On its way out
    /// `I_Error` stops the demo, and the end of a demo given with `-playdemo`
    /// is an ordinary end of the program (`G_CheckDemoStatusAtExit`). Only
    /// before the demo has started a fatal error is seen from outside.
    pub fn ending(&self, stop: Stop) -> Stop {
        match stop {
            Stop::Fatal(_) if self.demo.is_some() && self.single_demo => Stop::Quit,
            stop => stop,
        }
    }

    /// One tic of the game (`RunTic` in `d_main.c`, and `G_Ticker`).
    pub fn ticker(&mut self) -> Result<(), Stop> {
        let command = self.build_tic()?;
        self.do_advance_demo();
        for who in self.who_plays() {
            if self.players[who].state == PlayerState::Reborn {
                self.come_back(who)?;
            }
        }
        loop {
            match self.action {
                GameAction::Nothing => break,
                GameAction::LoadLevel => self.load_level()?,
                GameAction::Completed => self.do_completed()?,
                GameAction::Victory => self.start_finale(),
                GameAction::WorldDone => self.do_world_done()?,
                GameAction::PlayDemo => self.do_play_demo()?,
                GameAction::SaveGame => self.do_save_game()?,
                GameAction::LoadGame => self.do_load_game()?,
                GameAction::NewGame => self.do_new_game()?,
            }
        }

        for who in 0..MAXPLAYERS {
            // The end of the demo sends the others away.
            if !self.in_game[who] {
                continue;
            }
            // Without a demo the keyboard and the mouse make the command. They
            // are the first player's.
            self.players[who].cmd = if who == 0 { command } else { TicCmd::default() };
            if let Some(demo) = &mut self.demo {
                match demo.read() {
                    Some(command) => self.players[who].cmd = command,
                    None => self.end_demo()?,
                }
            }
            if self.players[who].cmd.forwardmove > TURBOTHRESHOLD {
                self.turbodetected[who] = true;
            }
            // Each of the four has one tic out of 128 for the message.
            let turn = self.gametic & 31 == 0 && (self.gametic >> 5) as usize % MAXPLAYERS == who;
            if turn && self.turbodetected[who] {
                // Never the name that the game data may have.
                let name = PLAYER_NAMES[who];
                self.players[self.console].message = Some(format!("{name} is turbo!"));
                self.turbodetected[who] = false;
            }
        }
        for who in self.who_plays() {
            self.special_buttons(self.players[who].cmd.buttons);
        }

        match self.gamestate {
            GameState::Level => {
                self.level_ticker()?;
                self.status_ticker();
                self.automap_ticker();
                self.message_ticker();
            }
            GameState::Intermission => self.intermission_ticker(),
            GameState::Finale => self.finale_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
        self.gametic = self.gametic.wrapping_add(1);
        Ok(())
    }

    /// What a command asks for besides moving: a pause, or a saved game.
    fn special_buttons(&mut self, buttons: u8) {
        if buttons & BT_SPECIAL == 0 {
            return;
        }
        match buttons & BT_SPECIALMASK {
            BTS_PAUSE => {
                self.paused = !self.paused;
                if self.paused {
                    self.sound.pause();
                } else {
                    self.sound.resume();
                }
            }
            BTS_SAVEGAME => {
                if self.save_description.is_empty() {
                    self.save_description = "NET GAME".into();
                }
                self.save_slot = usize::from((buttons & BTS_SAVEMASK) >> BTS_SAVESHIFT);
                self.action = GameAction::SaveGame;
            }
            _ => {}
        }
    }

    /// `G_CheckDemoStatus`: the end of a demo.
    fn end_demo(&mut self) -> Result<(), Stop> {
        if self.single_demo {
            return Err(Stop::Quit);
        }
        self.leave_demo();
        self.advance_demo();
        Ok(())
    }

    /// `P_Ticker`. While a menu is open the level stands still, but not a demo,
    /// and not before its first tic. `P_RespawnSpecials` does something in deathmatch only.
    fn level_ticker(&mut self) -> Result<(), Stop> {
        let menu = self.menu.active && self.demo.is_none() && self.players[self.who].viewz != 1;
        if self.paused || menu {
            return Ok(());
        }
        for who in self.who_plays() {
            self.as_player(who, Game::player_think)?;
        }
        self.run_thinkers()?;
        self.update_specials();
        self.leveltime = self.leveltime.wrapping_add(1);
        Ok(())
    }

    /// `P_RunThinkers`. Those that are added on the way get their turn in the
    /// same tic.
    fn run_thinkers(&mut self) -> Result<(), Stop> {
        let mut turn = self.thinkers.first();
        while let Some(id) = turn {
            self.think(id)?;
            turn = self.thinkers.after(id);
        }
        Ok(())
    }

    /// One thinker's turn. What was removed before leaves the list now; what
    /// goes in its own turn stays in it until the next tic.
    fn think(&mut self, id: ThinkerId) -> Result<(), Stop> {
        let sectors = &mut self.level.sectors;
        match self.thinkers.get_mut(id) {
            None => {}
            Some(Thinker::Removed) => self.thinkers.free(id),
            Some(Thinker::Mobj(_)) => self.mobj_think(id)?,
            Some(Thinker::LightFlash(l)) => {
                l.think(&mut sectors[l.sector].lightlevel, &mut self.random);
            }
            Some(Thinker::Strobe(l)) => l.think(&mut sectors[l.sector].lightlevel),
            Some(Thinker::Glow(l)) => l.think(&mut sectors[l.sector].lightlevel),
            Some(Thinker::FireFlicker(l)) => {
                l.think(&mut sectors[l.sector].lightlevel, &mut self.random);
            }
            Some(&mut Thinker::Door(mut door)) => {
                let done = self.vertical_door(&mut door)?;
                self.moved(id, Thinker::Door(door), done);
            }
            Some(&mut Thinker::Floor(mut floor)) => {
                let done = self.move_floor(&mut floor)?;
                self.moved(id, Thinker::Floor(floor), done);
            }
            Some(&mut Thinker::Plat(mut plat)) => {
                let done = self.plat_raise(id, &mut plat)?;
                self.moved(id, Thinker::Plat(plat), done);
            }
            Some(&mut Thinker::Ceiling(mut ceiling)) => {
                let done = self.move_ceiling(id, &mut ceiling)?;
                self.moved(id, Thinker::Ceiling(ceiling), done);
            }
        }
        Ok(())
    }

    /// Puts back what moves a sector after its turn, or removes it if it is
    /// done.
    fn moved(&mut self, id: ThinkerId, mover: Thinker, done: bool) {
        if done {
            self.thinkers.remove(id);
        } else if let Some(thinker) = self.thinkers.get_mut(id) {
            *thinker = mover;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        fixed::FRACUNIT,
        game::tests::{room, PLAYER},
        info::S_PISTOL,
        items::{WP_CHAINSAW, WP_PISTOL},
        mobj::VIEWHEIGHT,
        pspr::PS_WEAPON,
        random::Random,
        spec::{Button, ButtonPart},
    };

    /// A demo of E1M1 in the room, with these commands.
    fn demo(version: u8, commands: &[u8]) -> Vec<u8> {
        let header = [version, 2, 1, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0];
        [&header, commands, &[DEMOMARKER]].concat()
    }

    fn playing(special: i16, commands: &[u8]) -> Game {
        let mut g = room(special, &[PLAYER]);
        g.play_demo(demo(VERSION_19, commands)).unwrap();
        g
    }

    #[test]
    fn a_demo_turns_the_player_and_then_the_game_quits() {
        let mut g = playing(0, &[0, 0, 2, 0, 0, 0, 255, 0]);
        let angle = |g: &Game| g.thinkers[g.player_mo()].angle;
        assert_eq!(angle(&g), 0x4000_0000);
        g.ticker().unwrap();
        assert_eq!(angle(&g), 0x4200_0000);
        g.ticker().unwrap();
        assert_eq!((angle(&g), g.leveltime), (0x4100_0000, 2));
        assert_eq!(g.ticker(), Err(Stop::Quit));

        let mut g = room(0, &[PLAYER]);
        g.play_demo(demo(VERSION_191, &[0, 0, 0x34, 0x12, 0])).unwrap();
        g.ticker().unwrap();
        assert_eq!(angle(&g), 0x5234_0000);
    }

    #[test]
    fn a_fatal_error_during_a_demo_ends_like_the_demo() {
        let mut g = playing(0, &[0; 4]);
        g.level.sectors[0].special = 3;
        let stop = g.ticker().unwrap_err();
        assert!(matches!(stop, Stop::Fatal(_)));
        assert_eq!(g.ending(stop), Stop::Quit);

        // Before it has started it is an error.
        let mut g = room(0, &[PLAYER]);
        let stop = g.play_demo(demo(108, &[])).unwrap_err();
        assert!(matches!(g.ending(stop), Stop::Fatal(_)));
    }

    #[test]
    fn nothing_moves_in_a_pause() {
        let pause = [0, 0, 0, BT_SPECIAL | BTS_PAUSE];
        let mut g = playing(12, &[pause, [0; 4], pause].concat());
        let look = |g: &Game| (g.paused, g.leveltime, g.level.sectors[0].lightlevel);
        let steps = [(true, 0, 160), (true, 0, 160), (false, 1, 0)];
        for step in steps {
            g.ticker().unwrap();
            assert_eq!(look(&g), step);
        }
    }

    #[test]
    fn the_weapon_comes_up() {
        let mut g = playing(0, &[0; 4 * 20]);
        let sy = |g: &Game| g.players[g.who].psprites[PS_WEAPON].sy / FRACUNIT;
        // The first step is made when the level starts.
        assert_eq!(sy(&g), 122);
        for step in 1..=15 {
            g.ticker().unwrap();
            assert_eq!(sy(&g), 122 - 6 * step);
        }
        assert_eq!(g.players[g.who].psprites[PS_WEAPON].state, Some(S_PISTOL));
    }

    #[test]
    fn a_fall_bends_the_knees() {
        let mut g = playing(0, &[0; 4 * 3]);
        let id = g.player_mo();
        g.thinkers[id].z = 4 * FRACUNIT;
        g.thinkers[id].momz = -9 * FRACUNIT;
        g.ticker().unwrap();
        let mo = &g.thinkers[id];
        assert_eq!((mo.z, mo.momz), (0, 0));
        assert_eq!(g.players[g.who].deltaviewheight, -9 * FRACUNIT / 8);
        g.ticker().unwrap();
        assert_eq!(g.players[g.who].viewheight, VIEWHEIGHT - 9 * FRACUNIT / 8);
    }

    #[test]
    fn walls_scroll_and_switches_turn_back() {
        let mut g = playing(9, &[0; 4 * 2]);
        g.level.lines[1].special = 48;
        g.scrolling_lines = vec![1];
        g.buttons[3] = Some(Button {
            line: 0,
            part: ButtonPart::Middle,
            texture: 7,
            timer: 2,
        });
        g.ticker().unwrap();
        // The secret is found, once.
        assert_eq!((g.players[g.who].secretcount, g.level.sectors[0].special), (1, 0));
        assert_eq!(g.level.sides[0].midtexture, 0);
        g.ticker().unwrap();
        assert_eq!(g.level.sides[0].midtexture, 7);
        assert_eq!(g.level.sides[0].textureoffset, 2 * FRACUNIT);
        assert!(g.buttons.iter().all(Option::is_none));
    }

    /// A demo of two players, recorded by the second, with commands for each in
    /// turn.
    fn together(things: &[&[i16]], commands: &[u8]) -> Game {
        let starts: [&[i16]; 2] = [PLAYER, &[160, 160, 0, 2, 7]];
        let mut g = room(0, &[&starts, things].concat());
        let header = [VERSION_19, 2, 1, 1, 0, 0, 0, 1, 1, 1, 1, 0, 0];
        g.single_demo = false;
        g.next_demo = DemoSource::File([&header, commands, &[DEMOMARKER]].concat());
        g.do_play_demo().unwrap();
        g
    }

    #[test]
    fn two_players_move_by_their_own_commands() {
        let mut g = together(&[], &[0, 0, 2, 0, 0, 0, 255, 0]);
        assert_eq!((g.netgame, g.console, g.who, g.view_player), (true, 1, 1, 1));
        g.ticker().unwrap();
        let angles = [0, 1].map(|i| g.thinkers[g.players[i].mo.unwrap()].angle);
        assert_eq!(angles, [0x4200_0000, 0xff00_0000]);
        // After the demo the first player is alone.
        g.ticker().unwrap();
        assert_eq!((g.netgame, g.console, g.who), (false, 0, 0));
        assert_eq!(g.in_game, [true, false, false, false]);
    }

    #[test]
    fn keys_and_weapons_stay_for_the_others() {
        // A blue key and a shotgun, where the second player stands.
        let things: [&[i16]; 2] = [&[160, 160, 0, 5, 7], &[160, 160, 0, 2001, 7]];
        let mut g = together(&things, &[0; 8]);
        let count = g.thinkers.mobjs().count();
        let id = g.players[1].mo.unwrap();
        g.try_move(id, 161 * FRACUNIT, 160 * FRACUNIT).unwrap();
        assert_eq!((g.players[1].cards[0], g.players[1].weaponowned[2]), (true, true));
        assert_eq!((g.players[0].cards[0], g.players[0].weaponowned[2]), (false, false));
        assert_eq!((g.thinkers.mobjs().count(), g.who), (count, 1));
    }

    #[test]
    fn who_starts_a_level_first_is_heard_from_where_the_listener_was() {
        // The first player is put into the level before the second, who
        // listens, and starts at (64, 64) with a chainsaw.
        let next_random = |x, weapon| {
            let mut g = together(&[], &[0; 8]);
            g.players[0].readyweapon = weapon;
            let listener = g.players[1].mo.unwrap();
            g.thinkers[listener].x = x * FRACUNIT;
            g.random.clear();
            g.load_level().unwrap();
            // A sound that is heard has taken the first number.
            g.random.m_random()
        };
        let mut random = Random::default();
        let [first, second] = [random.m_random(), random.m_random()];
        assert_eq!(next_random(64 + 1000, WP_CHAINSAW), second);
        // Too far from there, though near the listener's new place.
        assert_eq!(next_random(64 + 1300, WP_CHAINSAW), first);
        assert_eq!(next_random(64 + 1000, WP_PISTOL), first);
    }

    #[test]
    fn one_of_two_comes_back_without_a_new_level() {
        let mut g = together(&[], &[0; 16]);
        let [first, second] = [0, 1].map(|i| g.players[i].mo.unwrap());
        g.damage_mobj(first, Some(second), Some(second), 1000).unwrap();
        assert_eq!(g.players[0].state, PlayerState::Dead);
        assert_eq!((g.players[1].frags[0], g.players[1].state), (1, PlayerState::Live));
        g.players[0].state = PlayerState::Reborn;
        g.ticker().unwrap();
        assert_eq!((g.players[0].health, g.leveltime), (100, 1));
        // The body is nobody's now.
        assert_ne!(g.players[0].mo, Some(first));
        assert_eq!((g.thinkers[first].player, g.bodies[0]), (None, Some(first)));
        assert_eq!(g.thinkers[g.players[0].mo.unwrap()].player, Some(0));
    }
}
