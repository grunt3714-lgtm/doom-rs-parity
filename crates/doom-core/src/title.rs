//! How a game starts, and the title pictures and demos that go round when
//! nobody plays (`D_DoomMain`, `D_DoAdvanceDemo` and `D_PageTicker` in
//! `d_main.c`).

use crate::{
    game::{Game, GameAction, GameMode, GameState, PlayerState, TICRATE},
    sounds::{MUS_DM2TTL, MUS_INTRO},
    stop::Stop,
    video::{self, Patch},
};

/// The variables of the title loop.
#[derive(Debug, Clone, Copy)]
pub struct Title {
    /// `advancedemo`: the next tic starts with the next part.
    advance: bool,
    /// `demosequence`
    part: i32,
    /// `pagename`, and `pagetic`: the tics that are left of it.
    page: &'static str,
    tics: i32,
}

impl Default for Title {
    fn default() -> Title {
        Title {
            advance: false,
            part: -1,
            page: "TITLEPIC",
            tics: 0,
        }
    }
}

/// What is known about an argument of the original: how many words follow it.
const ARGUMENTS: [(&str, usize); 7] = [
    ("-skill", 1),
    ("-episode", 1),
    ("-warp", 2),
    ("-nomonsters", 0),
    ("-fast", 0),
    ("-respawn", 0),
    ("-playdemo", 1),
];

impl Game {
    /// The end of `D_DoomMain`: what the command line asks for, or the title.
    pub(crate) fn start(&mut self, args: &[&str]) -> Result<(), Stop> {
        let commercial = self.mode == GameMode::Commercial;
        // Every argument is ported, or the run stops.
        let mut rest = args;
        while let Some((arg, more)) = rest.split_first() {
            let Some((name, words)) = ARGUMENTS.iter().find(|(name, _)| name == arg) else {
                return Stop::unported(&format!("the argument {arg}"));
            };
            let least = (*words).min(1);
            if more.len() < least {
                return Stop::unported(&format!("{name} without a value"));
            }
            let second = *words == 2 && !commercial && more.len() > 1;
            rest = &more[least + usize::from(second && !more[1].starts_with('-'))..];
        }

        // `M_CheckParm`: the first one counts.
        let after = |name: &str, n: usize| {
            let at = args.iter().position(|a| *a == name)?;
            args.get(at + n).copied()
        };
        // `myargv[p + 1][0] - zero`
        let digit = |text: &str, zero: u8| {
            let first = text.bytes().next().unwrap_or(0);
            i32::from(first) - i32::from(zero)
        };
        self.nomonsters = after("-nomonsters", 0).is_some();
        self.fast = after("-fast", 0).is_some();
        self.respawn = after("-respawn", 0).is_some();
        if let Some(name) = after("-playdemo", 1) {
            self.single_demo = true;
            self.defer_demo(name);
            return Ok(());
        }

        let (mut skill, mut episode, mut map) = (2, 1, 1);
        let mut autostart = false;
        if let Some(text) = after("-skill", 1) {
            skill = digit(text, b'1');
            autostart = true;
        }
        if let Some(text) = after("-episode", 1) {
            episode = digit(text, b'0');
            autostart = true;
        }
        if let Some(text) = after("-warp", 1) {
            if commercial {
                map = text.parse().or_else(|_| Stop::unported("this -warp"))?;
            } else {
                episode = digit(text, b'0');
                map = after("-warp", 2).map_or(1, |text| digit(text, b'0'));
            }
            autostart = true;
        }
        if autostart {
            return self.init_new(skill, episode, map);
        }
        self.start_title();
        Ok(())
    }

    /// `D_StartTitle`
    pub(crate) fn start_title(&mut self) {
        self.action = GameAction::Nothing;
        self.title.part = -1;
        self.advance_demo();
    }

    /// `D_AdvanceDemo`
    pub(crate) fn advance_demo(&mut self) {
        self.title.advance = true;
    }

    /// `D_DoAdvanceDemo`, if it is time for it.
    pub(crate) fn do_advance_demo(&mut self) {
        if !std::mem::take(&mut self.title.advance) {
            return;
        }
        self.players[self.console].state = PlayerState::Live;
        self.usergame = false;
        self.paused = false;
        self.action = GameAction::Nothing;

        let commercial = self.mode == GameMode::Commercial;
        let retail = self.mode == GameMode::Retail;
        self.title.part = (self.title.part + 1) % if retail { 7 } else { 6 };
        match self.title.part {
            0 => {
                self.show_page("TITLEPIC", if commercial { TICRATE * 11 } else { 170 });
                self.change_music(if commercial { MUS_DM2TTL } else { MUS_INTRO }, false);
            }
            1 => self.defer_demo("demo1"),
            2 => self.show_page("CREDIT", 200),
            3 => self.defer_demo("demo2"),
            4 if commercial => {
                self.show_page("TITLEPIC", TICRATE * 11);
                self.change_music(MUS_DM2TTL, false);
            }
            4 => self.show_page(if retail { "CREDIT" } else { "HELP2" }, 200),
            5 => self.defer_demo("demo3"),
            _ => self.defer_demo("demo4"),
        }
    }

    fn show_page(&mut self, page: &'static str, tics: i32) {
        self.gamestate = GameState::DemoScreen;
        self.title.page = page;
        self.title.tics = tics;
    }

    /// `D_PageTicker`
    pub(crate) fn page_ticker(&mut self) {
        self.title.tics -= 1;
        if self.title.tics < 0 {
            self.advance_demo();
        }
    }
}

/// `D_PageDrawer`
pub(crate) fn draw(game: &Game, screen: &mut [u8]) -> Result<(), String> {
    let name = game.defs.strings.get(game.title.page);
    video::draw_patch(screen, 0, 0, Patch::new(game.wad.lump_by_name(name)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    #[test]
    fn the_title_makes_room_for_a_demo() {
        let mut g = room(0, &[PLAYER]);
        g.start(&[]).unwrap();
        for _ in 0..171 {
            g.ticker().unwrap();
            assert_eq!((g.gamestate, g.title.page), (GameState::DemoScreen, "TITLEPIC"));
        }
        // This game data has no demo.
        assert!(matches!(g.ticker(), Err(Stop::Fatal(_))));
    }

    #[test]
    fn arguments_choose_the_level() {
        let mut g = room(0, &[PLAYER]);
        g.start(&["-skill", "4", "-nomonsters", "-warp", "1", "1"]).unwrap();
        assert_eq!((g.skill, g.episode, g.map, g.nomonsters), (3, 1, 1, true));
        assert_eq!((g.gamestate, g.usergame), (GameState::Level, true));
        g.start(&["-warp", "1", "-fast"]).unwrap();
        assert_eq!((g.skill, g.map, g.fast), (2, 1, true));
        assert!(matches!(g.start(&["-deathmatch"]), Err(Stop::Unported(_))));
        assert!(matches!(g.start(&["-skill"]), Err(Stop::Unported(_))));
    }
}
