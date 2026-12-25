//! The cheats (`ST_Responder` in `st_stuff.c`, and `m_cheat.c`): words that the
//! player types while the game goes on.

use crate::{
    deh::Cheat,
    game::{Game, GameMode, CF_GODMODE, CF_NOCLIP, SK_NIGHTMARE},
    items::{PW_INVULNERABILITY, PW_STRENGTH, WP_CHAINSAW},
    sounds::{MUS_E1M1, MUS_RUNNIN},
    stop::Stop,
    strings::*,
};

/// `ST_MSGWIDTH`: the size of the text about the player's position.
const POSITION_SIZE: usize = 52;

/// How much of a cheat has been typed: the changing part of `cheatseq_t`.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Typed {
    chars: usize,
    params: usize,
    /// `parameter_buf`
    param: [u8; 2],
}

impl Typed {
    /// `cht_CheckCheat`: whether this key completes the cheat.
    pub(crate) fn check(&mut self, cheat: &Cheat, key: u8) -> bool {
        let word = cheat.sequence.as_bytes();
        if cheat.parameter_chars > 0 && word.len() < cheat.sequence_len {
            return false;
        }
        if let Some(&next) = word.get(self.chars) {
            self.chars = if key == next { self.chars + 1 } else { 0 };
            self.params = 0;
        } else if self.params < cheat.parameter_chars {
            self.param[self.params] = key;
            self.params += 1;
        }
        let done = self.chars >= word.len() && self.params >= cheat.parameter_chars;
        if done {
            self.chars = 0;
            self.params = 0;
        }
        done
    }

    /// The two characters after a cheat, minus `zero` (`cht_GetParam`).
    fn digits(&self, zero: u8) -> (i32, i32) {
        // The original's characters have a sign.
        let digit = |c: u8| i32::from(c as i8) - i32::from(zero);
        (digit(self.param[0]), digit(self.param[1]))
    }
}

/// What has been typed of each cheat.
#[derive(Debug, Clone, Copy, Default)]
pub struct CheatKeys {
    mus: Typed,
    choppers: Typed,
    god: Typed,
    ammo: Typed,
    ammonokey: Typed,
    noclip: Typed,
    powerup: [Typed; 7],
    clev: Typed,
    mypos: Typed,
}

impl Game {
    /// The part of `ST_Responder` for a key that goes down.
    pub(crate) fn cheat_responder(&mut self, key: i32) -> Result<(), Stop> {
        let key = key as u8;
        if !self.netgame && self.skill != SK_NIGHTMARE {
            self.type_cheat(key)?;
        }
        if !self.netgame && self.typed.clev.check(&self.defs.cheats.clev, key) {
            self.warp_cheat();
        }
        Ok(())
    }

    /// The cheats that do not work in nightmare. The order counts: a key that
    /// completes a cheat is not seen by those after it.
    fn type_cheat(&mut self, key: u8) -> Result<(), Stop> {
        let commercial = self.mode == GameMode::Commercial;
        let (typed, cheats) = (&mut self.typed, &self.defs.cheats);
        let noclip = if commercial { &cheats.commercial_noclip } else { &cheats.noclip };
        if typed.god.check(&cheats.god, key) {
            self.players[self.who].cheats ^= CF_GODMODE;
            if self.players[self.who].cheats & CF_GODMODE != 0 {
                let health = self.defs.misc.god_mode_health;
                if let Some(mo) = self.players[self.who].mo {
                    self.thinkers[mo].health = health;
                }
                self.players[self.who].health = health;
                self.tell(STSTR_DQDON);
            } else {
                self.tell(STSTR_DQDOFF);
            }
        } else if typed.ammonokey.check(&cheats.ammonokey, key) {
            let misc = &self.defs.misc;
            self.give_arsenal(misc.idfa_armor, misc.idfa_armor_class);
            self.tell(STSTR_FAADDED);
        } else if typed.ammo.check(&cheats.ammo, key) {
            let misc = &self.defs.misc;
            self.give_arsenal(misc.idkfa_armor, misc.idkfa_armor_class);
            self.players[self.who].cards.fill(true);
            self.tell(STSTR_KFAADDED);
        } else if typed.mus.check(&cheats.mus, key) {
            self.music_cheat()?;
        } else if typed.noclip.check(noclip, key) {
            self.players[self.who].cheats ^= CF_NOCLIP;
            let on = self.players[self.who].cheats & CF_NOCLIP != 0;
            self.tell(if on { STSTR_NCON } else { STSTR_NCOFF });
        }

        for power in 0..6 {
            if self.typed.powerup[power].check(&self.defs.cheats.powerup[power], key) {
                if self.players[self.who].powers[power] == 0 {
                    self.give_power(power);
                } else {
                    // It ends with the next tic, or now.
                    self.players[self.who].powers[power] = i32::from(power != PW_STRENGTH);
                }
                self.tell(STSTR_BEHOLDX);
            }
        }

        let (typed, cheats) = (&mut self.typed, &self.defs.cheats);
        if typed.powerup[6].check(&cheats.powerup[6], key) {
            self.tell(STSTR_BEHOLD);
        } else if typed.choppers.check(&cheats.choppers, key) {
            self.players[self.who].weaponowned[WP_CHAINSAW] = true;
            self.players[self.who].powers[PW_INVULNERABILITY] = 1;
            self.tell(STSTR_CHOPPERS);
        } else if typed.mypos.check(&cheats.mypos, key) {
            let mo = &self.thinkers[self.player_mo()];
            let mut text = format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", mo.angle, mo.x, mo.y);
            text.truncate(POSITION_SIZE - 1);
            self.players[self.who].message = Some(text);
        }
        Ok(())
    }

    /// All weapons with all their ammunition, and armor.
    fn give_arsenal(&mut self, armor: i32, class: i32) {
        let player = &mut self.players[self.who];
        player.armorpoints = armor;
        player.armortype = class;
        player.weaponowned.fill(true);
        player.ammo = player.maxammo;
    }

    /// `idmus`: another song.
    fn music_cheat(&mut self) -> Result<(), Stop> {
        let typed = self.typed.mus;
        // Before "The Ultimate DOOM", DOOM looked for the songs of DOOM II.
        let doom_songs = self.mode == GameMode::Retail;
        let (number, last, song) = if doom_songs {
            let (episode, map) = typed.digits(b'1');
            let number = episode * 9 + map;
            (number, 31, MUS_E1M1 as i32 + number)
        } else {
            let (tens, ones) = typed.digits(b'0');
            let number = tens * 10 + ones;
            (number, 35, MUS_RUNNIN as i32 + number - 1)
        };
        if number > last {
            self.tell(STSTR_NOMUS);
            return Ok(());
        }
        self.tell(STSTR_MUS);
        let song = usize::try_from(song).unwrap_or(0);
        self.change_music(song, true);
        // A song that is not there ends the game at once.
        self.sound.check()
    }

    /// `idclev`: another level, if there can be one.
    fn warp_cheat(&mut self) {
        let (first, second) = self.typed.clev.digits(b'0');
        let (episode, map) = match self.mode {
            GameMode::Commercial => (0, first * 10 + second),
            _ => (first, second),
        };
        let there = match self.mode {
            GameMode::Commercial => (1..=40).contains(&map),
            GameMode::Retail => (1..=4).contains(&episode) && (1..=9).contains(&map),
            _ => (1..=3).contains(&episode) && (1..=9).contains(&map),
        };
        if there {
            self.tell(STSTR_CLEV);
            self.defer_new_game(self.skill, episode, map);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::{
            tests::{room, PLAYER},
            GameAction,
        },
        items::PW_INFRARED,
    };

    fn play() -> Game {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g
    }

    /// Types a word, and tells what the player is told.
    fn say(g: &mut Game, word: &str) -> Option<String> {
        word.bytes().for_each(|c| g.cheat_responder(c.into()).unwrap());
        g.players[g.who].message.take()
    }

    #[test]
    fn a_wrong_key_starts_the_word_anew() {
        let mut g = play();
        assert_eq!(say(&mut g, "iddqiddqd"), None);
        assert_eq!(say(&mut g, "iddqd").as_deref(), Some(STSTR_DQDON));
        // The key that is wrong does not count as the first of the word.
        assert_eq!(say(&mut g, "iiddqd"), None);
        assert_eq!(say(&mut g, "iddqd").as_deref(), Some(STSTR_DQDOFF));
    }

    #[test]
    fn cheats_give_things() {
        let mut g = play();
        say(&mut g, "idkfa");
        assert_eq!((g.players[g.who].armorpoints, g.players[g.who].cards), (200, [true; 6]));
        assert_eq!((g.players[g.who].ammo, g.players[g.who].weaponowned), (g.players[g.who].maxammo, [true; 9]));
        say(&mut g, "idbeholdl");
        assert!(g.players[g.who].powers[PW_INFRARED] > 1);
        say(&mut g, "idbeholdl");
        assert_eq!(g.players[g.who].powers[PW_INFRARED], 1);
        for expected in [1, 0] {
            say(&mut g, "idbeholds");
            assert_eq!(g.players[g.who].powers[PW_STRENGTH], expected);
        }
        assert_eq!(say(&mut g, "idmypos").unwrap(), "ang=0x40000000;x,y=(0x400000,0x400000)");
    }

    #[test]
    fn a_warp_works_in_nightmare_but_only_to_real_levels() {
        let mut g = play();
        g.skill = SK_NIGHTMARE;
        assert_eq!(say(&mut g, "iddqd"), None);
        assert_eq!((say(&mut g, "idclev40"), g.action), (None, GameAction::Nothing));
        assert_eq!(say(&mut g, "idclev19").as_deref(), Some(STSTR_CLEV));
        assert_eq!((g.action, g.new_game), (GameAction::NewGame, (SK_NIGHTMARE, 1, 9)));
    }

    #[test]
    fn a_song_that_is_not_there_is_fatal() {
        let mut g = play();
        assert_eq!(say(&mut g, "idmus99").as_deref(), Some(STSTR_NOMUS));
        // This level has no music either.
        assert!(g.sound.check().is_err());
        say(&mut g, "idmus0");
        assert!(matches!(g.cheat_responder(b'1'.into()), Err(Stop::Fatal(_))));
    }
}
