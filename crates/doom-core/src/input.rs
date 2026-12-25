//! The keys of the player (`G_Responder` and `G_BuildTiccmd` in `g_game.c`).
//! Only those that also end the waiting between two levels are ported: fire and
//! use.

use crate::{
    game::{Game, TicCmd, BT_ATTACK, BT_USE},
    stop::Stop,
};

/// `key_use` and `key_fire`: the space bar and the right control key.
pub(crate) const KEY_USE: i32 = b' ' as i32;
pub(crate) const KEY_FIRE: i32 = 0x80 + 0x1d;

/// A key that goes down or up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    /// The poll that finds it. There is one in every tic.
    pub tic: i32,
    pub code: i32,
    pub down: bool,
}

/// The keys of a script, and what they did.
#[derive(Debug, Clone, Default)]
pub struct Input {
    /// What is still to come, the next one last.
    events: Vec<KeyEvent>,
    polls: i32,
    /// `gamekeydown`, for fire and use.
    fire: bool,
    usage: bool,
}

impl Input {
    pub(crate) fn new(mut events: Vec<KeyEvent>) -> Input {
        events.reverse();
        Input {
            events,
            ..Input::default()
        }
    }

    /// A new level starts with no key down (`G_DoLoadLevel`).
    pub(crate) fn release(&mut self) {
        (self.fire, self.usage) = (false, false);
    }

    /// `I_StartTic`: an event waits for those before it, even if its time has
    /// come.
    fn next(&mut self) -> Option<KeyEvent> {
        let polls = self.polls;
        self.events.pop_if(|event| event.tic <= polls)
    }
}

impl Game {
    /// `BuildNewTic` in `d_loop.c`: the command that the keys make for the next
    /// tic.
    pub(crate) fn build_command(&mut self) -> Result<TicCmd, Stop> {
        self.input.polls += 1;
        while let Some(KeyEvent { code, down, .. }) = self.input.next() {
            if down && self.finale_responder() {
                continue;
            }
            match code {
                KEY_FIRE => self.input.fire = down,
                KEY_USE => self.input.usage = down,
                _ => return Stop::unported(&format!("the key {code}")),
            }
        }
        let fire = if self.input.fire { BT_ATTACK } else { 0 };
        let usage = if self.input.usage { BT_USE } else { 0 };
        Ok(TicCmd {
            buttons: fire | usage,
            ..TicCmd::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    #[test]
    fn keys_are_down_until_they_go_up_or_a_level_starts() {
        let key = |tic, code, down| KeyEvent { tic, code, down };
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.input = Input::new(vec![
            key(2, KEY_FIRE, true),
            key(4, KEY_USE, true),
            // Too late: it comes after the one before.
            key(3, KEY_FIRE, false),
            key(7, b'x'.into(), true),
        ]);
        let mut buttons = || g.build_command().unwrap().buttons;
        assert_eq!([(); 4].map(|()| buttons()), [0, BT_ATTACK, BT_ATTACK, BT_USE]);
        assert_eq!(buttons(), BT_USE);
        g.load_level().unwrap();
        assert_eq!(g.build_command().unwrap().buttons, 0);
        assert!(matches!(g.build_command(), Err(Stop::Unported(_))));
    }
}
