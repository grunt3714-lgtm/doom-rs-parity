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

/// The arguments of the original that are ported.
const ARGUMENTS: [&str; 7] =
    ["-skill", "-episode", "-warp", "-nomonsters", "-fast", "-respawn", "-playdemo"];

/// `M_CheckParmWithArgs`: the words after the first `name` that has at least
/// `count` of them. They can be anything, also other arguments.
fn find<'a>(args: &'a [&'a str], name: &str, count: usize) -> Option<&'a [&'a str]> {
    let last = args.len().saturating_sub(count);
    let at = args[..last].iter().position(|a| a.eq_ignore_ascii_case(name))?;
    Some(&args[at + 1..])
}

/// `atoi`: the number that a word starts with, or 0. It is read as a `long`,
/// and its lower half counts.
fn atoi(word: &str) -> i32 {
    let digits = word.strip_prefix(['+', '-']).unwrap_or(word);
    let sign = if word.starts_with('-') { -1 } else { 1 };
    let digits = digits.bytes().take_while(u8::is_ascii_digit).map(|d| i64::from(d - b'0'));
    digits.fold(0_i64, |n, digit| n.saturating_mul(10).saturating_add(sign * digit)) as i32
}

impl Game {
    /// The end of `D_DoomMain`: what the command line asks for, or the title.
    pub(crate) fn start(&mut self, args: &[&str]) -> Result<(), Stop> {
        let commercial = self.mode == GameMode::Commercial;
        // Every argument is ported, or the run stops. Other words do nothing,
        // and neither do -1, -2 and -3, which are sizes of the window.
        let is_ported = |arg: &str| ARGUMENTS.iter().any(|a| a.eq_ignore_ascii_case(arg));
        let is_argument = |arg: &str| {
            let name = arg.strip_prefix('-');
            name.is_some_and(|name| name.starts_with(|c: char| c.is_ascii_alphabetic()))
        };
        if let Some(arg) = args.iter().find(|a| is_argument(a) && !is_ported(a)) {
            return Stop::unported(&format!("the argument {arg}"));
        }
        // `myargv[p + 1][0] - zero`
        let digit = |text: &str, zero: u8| {
            let first = text.bytes().next().unwrap_or(0);
            i32::from(first) - i32::from(zero)
        };
        self.nomonsters = find(args, "-nomonsters", 0).is_some();
        self.fast = find(args, "-fast", 0).is_some();
        self.respawn = find(args, "-respawn", 0).is_some();
        if let Some([name, ..]) = find(args, "-playdemo", 1) {
            self.single_demo = true;
            self.defer_demo(name);
            return Ok(());
        }

        let (mut skill, mut episode, mut map) = (2, 1, 1);
        let mut autostart = false;
        if let Some([text, ..]) = find(args, "-skill", 1) {
            skill = digit(text, b'1');
            autostart = true;
        }
        if let Some([text, ..]) = find(args, "-episode", 1) {
            episode = digit(text, b'0');
            autostart = true;
        }
        if let Some([text, more @ ..]) = find(args, "-warp", 1) {
            if commercial {
                map = atoi(text);
            } else {
                episode = digit(text, b'0');
                map = more.first().map_or(1, |text| digit(text, b'0'));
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
        // Any case, any number of times, and with words that mean nothing.
        g.start(&["-WARP", "1x", "-skill", "-skill", "5", "end"]).unwrap();
        assert_eq!((g.skill, g.episode, g.map), (b'-' as i32 - b'1' as i32, 1, 1));
        assert!(!g.nomonsters && !g.fast);
        // A value can look like an argument, and an argument can be a value.
        g.start(&["-warp", "1", "-1", "-+3"]).unwrap();
        // `G_InitNew` makes 1 of a map below 1.
        assert_eq!((g.episode, g.map), (1, 1));
    }

    #[test]
    fn the_warp_of_doom2_is_one_number() {
        let mut g = room(0, &[PLAYER]);
        g.mode = GameMode::Commercial;
        // The room is no level of DOOM II, so the start ends there.
        for (args, fast, map) in [
            (["-warp", "7x", "1"], false, "MAP07"),
            (["-warp", "3", "-1"], false, "MAP03"),
            (["-warp", "-fast", "7"], true, "MAP01"),
        ] {
            let end = g.start(&args);
            assert!(matches!(&end, Err(Stop::Fatal(text)) if text.contains(map)), "{end:?}");
            assert_eq!(g.fast, fast);
        }
    }

    #[test]
    fn an_argument_without_its_value_is_none() {
        let mut g = room(0, &[PLAYER]);
        g.start(&["-skill"]).unwrap();
        g.ticker().unwrap();
        assert_eq!(g.gamestate, GameState::DemoScreen);
        assert_eq!(["12", "7x", "-3", "+5", "x"].map(atoi), [12, 7, -3, 5, 0]);
        let large = ["99999999999", "99999999999999999999", "-99999999999999999999"];
        assert_eq!(large.map(atoi), [1215752191, -1, 0]);
    }
}
