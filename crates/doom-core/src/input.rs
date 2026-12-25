//! What the player does with the keyboard and the mouse (`d_event.c`, and
//! `G_Responder` and `G_BuildTiccmd` in `g_game.c`).

use crate::{
    game::{Game, GameAction, GameState, TicCmd, BTS_PAUSE, BTS_SAVEGAME, BT_ATTACK, BT_CHANGE},
    game::{BTS_SAVESHIFT, BT_SPECIAL, BT_USE, BT_WEAPONSHIFT, MAXPLAYERS},
    intermission::FinaleStage,
    stop::Stop,
};
use std::collections::VecDeque;

/// The codes of keys that are no characters (`doomkeys.h`).
pub mod keys {
    pub const RIGHTARROW: i32 = 0xae;
    pub const LEFTARROW: i32 = 0xac;
    pub const UPARROW: i32 = 0xad;
    pub const DOWNARROW: i32 = 0xaf;
    pub const ESCAPE: i32 = 27;
    pub const ENTER: i32 = 13;
    pub const TAB: i32 = 9;
    pub const F1: i32 = 0x80 + 0x3b;
    pub const F2: i32 = 0x80 + 0x3c;
    pub const F3: i32 = 0x80 + 0x3d;
    pub const F4: i32 = 0x80 + 0x3e;
    pub const F5: i32 = 0x80 + 0x3f;
    pub const F6: i32 = 0x80 + 0x40;
    pub const F7: i32 = 0x80 + 0x41;
    pub const F8: i32 = 0x80 + 0x42;
    pub const F9: i32 = 0x80 + 0x43;
    pub const F10: i32 = 0x80 + 0x44;
    pub const F11: i32 = 0x80 + 0x57;
    pub const F12: i32 = 0x80 + 0x58;
    pub const BACKSPACE: i32 = 0x7f;
    pub const PAUSE: i32 = 0xff;
    pub const RSHIFT: i32 = 0x80 + 0x36;
    pub const RCTRL: i32 = 0x80 + 0x1d;
    pub const RALT: i32 = 0x80 + 0x38;
    pub const CAPSLOCK: i32 = 0x80 + 0x3a;
    pub const NUMLOCK: i32 = 0x80 + 0x45;
    pub const SCRLCK: i32 = 0x80 + 0x46;
}

// What the keys do in a level (`m_controls.c`).
const KEY_STRAFELEFT: i32 = b',' as i32;
const KEY_STRAFERIGHT: i32 = b'.' as i32;
const KEY_USE: i32 = b' ' as i32;
const KEY_FIRE: i32 = keys::RCTRL;
const KEY_STRAFE: i32 = keys::RALT;
const KEY_SPEED: i32 = keys::RSHIFT;
/// Of the first of eight weapons.
const KEY_WEAPON_1: i32 = b'1' as i32;

/// `MAXEVENTS`: the original's queue is a ring of this size.
const MAXEVENTS: usize = 64;

// For walking and running.
const FORWARDMOVE: [i32; 2] = [0x19, 0x32];
const SIDEMOVE: [i32; 2] = [0x18, 0x28];
const ANGLETURN: [i32; 2] = [640, 1280];
/// A turn starts slowly, for so many tics.
const SLOWTURN: i32 = 320;
const SLOWTURNTICS: i32 = 6;
/// `MAXPLMOVE`
const MAXPLMOVE: i32 = FORWARDMOVE[1];

/// `event_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Key { code: i32, down: bool },
    /// The buttons that are down, one bit for each, and the way it went.
    Mouse { buttons: i32, dx: i32, dy: i32 },
}

/// A mouse button that uses things when it is clicked twice.
#[derive(Debug, Clone, Copy, Default)]
struct DoubleClick {
    /// `dclickstate`: whether it was down.
    down: bool,
    /// `dclicktime`: since when.
    tics: i32,
    clicks: i32,
}

impl DoubleClick {
    /// One tic. Whether this is the second click.
    fn tick(&mut self, down: bool) -> bool {
        if down != self.down && self.tics > 1 {
            self.down = down;
            self.clicks += i32::from(down);
            if self.clicks == 2 {
                self.clicks = 0;
                return true;
            }
            self.tics = 0;
        } else {
            self.tics += 1;
            if self.tics > 20 {
                self.clicks = 0;
                self.down = false;
            }
        }
        false
    }
}

/// The events that wait for the next tic, and what the others did to the keyboard and the mouse.
#[derive(Debug, Clone)]
pub struct Input {
    /// Each with the poll that finds it, in the order of the script. Those of
    /// a real keyboard and mouse have 0, the next one.
    events: VecDeque<(i32, Event)>,
    /// How often the game asked for events: once in a tic.
    polls: i32,

    /// `gamekeydown`
    down: [bool; 256],
    /// `mousebuttons`: fire, strafe, forward and speed.
    buttons: [bool; 4],
    /// `mousex` and `mousey`: the way in this tic.
    mouse: (i32, i32),
    /// `turnheld`: for how many tics the player has turned.
    turnheld: i32,
    forward_click: DoubleClick,
    strafe_click: DoubleClick,
    /// `sendpause` and `sendsave`: for the next command.
    pause: bool,
    save: bool,
}

impl Default for Input {
    fn default() -> Input {
        Input::new(Vec::new())
    }
}

impl Input {
    pub(crate) fn new(events: Vec<(i32, Event)>) -> Input {
        Input {
            events: events.into(),
            polls: 0,
            down: [false; 256],
            buttons: [false; 4],
            mouse: (0, 0),
            turnheld: 0,
            forward_click: DoubleClick::default(),
            strafe_click: DoubleClick::default(),
            pause: false,
            save: false,
        }
    }

    /// `D_PostEvent`: something that happened just now.
    pub fn post(&mut self, event: Event) {
        self.events.push_back((0, event));
    }

    /// `I_StartTic`: what happened since the last tic.
    fn poll(&mut self) -> Vec<Event> {
        self.polls += 1;
        // An event waits for those before it, even if its time has come.
        let count = self.events.iter().take_while(|(tic, _)| *tic <= self.polls).count();
        let mut events: Vec<Event> = self.events.drain(..count).map(|(_, e)| e).collect();
        // A full round of the ring looks like nothing at all.
        events.drain(..count / MAXEVENTS * MAXEVENTS);
        events
    }

    /// A new level: nothing is down (`G_DoLoadLevel`).
    pub(crate) fn release(&mut self) {
        self.down = [false; 256];
        self.buttons = [false; 4];
        self.mouse = (0, 0);
        self.pause = false;
        self.save = false;
    }

    /// The next command saves the game.
    pub(crate) fn send_save(&mut self) {
        self.save = true;
    }

    fn is_down(&self, key: i32) -> bool {
        self.down[key as usize]
    }

    /// `G_BuildTiccmd`. `slot` is where the game is saved, if it is.
    fn command(&mut self, slot: usize) -> TicCmd {
        let mut cmd = TicCmd::default();
        let [fire, strafe_button, forward_button, speed_button] = self.buttons;
        let strafe = self.is_down(KEY_STRAFE) || strafe_button;
        let speed = usize::from(self.is_down(KEY_SPEED) || speed_button);
        let (left, right) = (self.is_down(keys::LEFTARROW), self.is_down(keys::RIGHTARROW));
        self.turnheld = if left || right { self.turnheld + 1 } else { 0 };

        // Keys for opposite ways cancel each other.
        let both = |more: bool, less: bool, by: i32| (i32::from(more) - i32::from(less)) * by;
        let (mut forward, mut side, mut turn) = (0, 0, 0);
        if strafe {
            side += both(right, left, SIDEMOVE[speed]);
        } else {
            let slow = self.turnheld < SLOWTURNTICS;
            turn += both(left, right, if slow { SLOWTURN } else { ANGLETURN[speed] });
        }
        let (up, down) = (self.is_down(keys::UPARROW), self.is_down(keys::DOWNARROW));
        forward += both(up, down, FORWARDMOVE[speed]);
        let (left, right) = (self.is_down(KEY_STRAFELEFT), self.is_down(KEY_STRAFERIGHT));
        side += both(right, left, SIDEMOVE[speed]);

        if self.is_down(KEY_FIRE) || fire {
            cmd.buttons |= BT_ATTACK;
        }
        if self.is_down(KEY_USE) {
            cmd.buttons |= BT_USE;
            self.forward_click.clicks = 0;
        }
        if let Some(weapon) = (0..8).find(|&i| self.is_down(KEY_WEAPON_1 + i)) {
            cmd.buttons |= BT_CHANGE | (weapon as u8) << BT_WEAPONSHIFT;
        }

        forward += both(forward_button, false, FORWARDMOVE[speed]);
        for (click, down) in [
            (&mut self.forward_click, forward_button),
            (&mut self.strafe_click, strafe_button),
        ] {
            if click.tick(down) {
                cmd.buttons |= BT_USE;
            }
        }
        let (x, y) = std::mem::take(&mut self.mouse);
        forward = forward.wrapping_add(y);
        if strafe {
            side = side.wrapping_add(x.wrapping_mul(2));
        } else {
            turn = turn.wrapping_sub(x.wrapping_mul(8));
        }

        cmd.forwardmove = forward.clamp(-MAXPLMOVE, MAXPLMOVE) as i8;
        cmd.sidemove = side.clamp(-MAXPLMOVE, MAXPLMOVE) as i8;
        cmd.angleturn = turn as i16;
        if std::mem::take(&mut self.pause) {
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if std::mem::take(&mut self.save) {
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | (slot as u8) << BTS_SAVESHIFT;
        }
        cmd
    }
}

impl Game {
    /// `BuildNewTic` in `d_loop.c`: the player's events go to the menu and to
    /// the game. What the keys and the mouse say is the command for the tic.
    pub(crate) fn build_tic(&mut self) -> Result<TicCmd, Stop> {
        for event in self.input.poll() {
            if !self.menu_responder(event)? {
                self.game_responder(event)?;
            }
        }
        self.menu.tick();
        Ok(self.input.command(self.save_slot))
    }

    /// `G_Responder`. Whether the event was for the game does not matter.
    fn game_responder(&mut self, event: Event) -> Result<(), Stop> {
        let pressed = match event {
            Event::Key { code, down } => down.then_some(code),
            Event::Mouse { .. } => None,
        };
        let level = self.gamestate == GameState::Level;
        // Shows what the next player sees.
        if level && pressed == Some(keys::F12) {
            loop {
                self.view_player = (self.view_player + 1) % MAXPLAYERS;
                if self.in_game[self.view_player] || self.view_player == self.console {
                    return Ok(());
                }
            }
        }
        // Any key opens the menu if nobody plays.
        let demo = self.demo.is_some() || self.gamestate == GameState::DemoScreen;
        if self.action == GameAction::Nothing && !self.single_demo && demo {
            let clicked = matches!(event, Event::Mouse { buttons, .. } if buttons != 0);
            if pressed.is_some() || clicked {
                self.start_control_panel();
            }
            return Ok(());
        }

        if level {
            if pressed == Some(keys::ENTER) {
                self.messages.show_again();
                return Ok(());
            }
            if let Some(key) = pressed {
                self.cheat_responder(key)?;
            }
            if self.automap_responder(event)? {
                return Ok(());
            }
        }
        let cast = self.gamestate == GameState::Finale && self.finale_stage == FinaleStage::Cast;
        if cast && pressed.is_some() {
            return Stop::unported("F_CastResponder");
        }

        match event {
            // The keys to the next and the last weapon, which no keyboard has.
            Event::Key { code: 0, down: true } => return Stop::unported("G_NextWeapon"),
            Event::Key { code: keys::PAUSE, down: true } => self.input.pause = true,
            Event::Key { code, down } => {
                if let Some(key) = usize::try_from(code).ok().and_then(|c| self.input.down.get_mut(c))
                {
                    *key = down;
                }
            }
            Event::Mouse { buttons, dx, dy } => {
                for (i, down) in self.input.buttons.iter_mut().enumerate() {
                    *down = buttons & 1 << i != 0;
                }
                let scale = |way: i32| way.wrapping_mul(self.menu.sensitivity + 5) / 10;
                self.input.mouse = (scale(dx), scale(dy));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    fn key(tic: i32, code: i32, down: bool) -> (i32, Event) {
        (tic, Event::Key { code, down })
    }

    fn playing(events: Vec<(i32, Event)>) -> Game {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.input = Input::new(events);
        g
    }

    #[test]
    fn a_turn_starts_slowly_and_opposite_keys_cancel() {
        let mut g = playing(vec![
            key(2, keys::LEFTARROW, true),
            key(8, keys::RSHIFT, true),
            key(9, keys::RIGHTARROW, true),
            key(10, keys::RALT, true),
            key(10, keys::LEFTARROW, false),
        ]);
        let cmds: Vec<_> = (0..10).map(|_| g.build_tic().unwrap()).collect();
        let turns: Vec<_> = cmds.iter().map(|c| c.angleturn).collect();
        assert_eq!(turns, [0, 320, 320, 320, 320, 320, 640, 1280, 0, 0]);
        assert_eq!((cmds[8].sidemove, cmds[9].sidemove), (0, 0x28));
    }

    #[test]
    fn keys_make_buttons_until_the_level_ends() {
        let mut g = playing(vec![
            key(1, keys::RCTRL, true),
            key(2, KEY_USE, true),
            key(2, b'3'.into(), true),
            key(4, keys::PAUSE, true),
        ]);
        let mut buttons = || g.build_tic().unwrap().buttons;
        let weapon = BT_CHANGE | 2 << BT_WEAPONSHIFT;
        let all = BT_ATTACK | BT_USE | weapon;
        assert_eq!([(); 5].map(|()| buttons()), [1, all, all, BT_SPECIAL | BTS_PAUSE, all]);
        g.input.release();
        assert_eq!(g.build_tic().unwrap(), TicCmd::default());
    }

    #[test]
    fn the_mouse_moves_once_and_two_clicks_use() {
        let mouse = |tic, buttons, dx, dy| (tic, Event::Mouse { buttons, dx, dy });
        let mut g = playing(vec![
            mouse(1, 0, 10, 100),
            mouse(3, 4, 0, 0),
            mouse(5, 0, 0, 0),
            mouse(7, 4, 0, 0),
        ]);
        let cmds: Vec<_> = (0..10).map(|_| g.build_tic().unwrap()).collect();
        assert_eq!((cmds[0].forwardmove, cmds[0].angleturn), (0x32, -80));
        assert_eq!((cmds[1].forwardmove, cmds[1].angleturn), (0, 0));
        assert_eq!(cmds[2].forwardmove, 0x19);
        // A change of the button counts from the third tic after the last one.
        let uses: Vec<_> = (0..10).filter(|&i| cmds[i].buttons & BT_USE != 0).collect();
        assert_eq!(uses, [8]);
    }

    #[test]
    fn a_full_round_of_the_queue_is_lost() {
        let mut events = vec![key(1, keys::RCTRL, true); 64];
        assert!(Input::new(events.clone()).poll().is_empty());
        events.push(key(1, KEY_USE, true));
        assert_eq!(Input::new(events).poll().len(), 1);
    }

    #[test]
    fn an_event_that_just_happened_counts_at_once() {
        let mut g = playing(vec![]);
        g.build_tic().unwrap();
        g.input.post(Event::Key { code: keys::UPARROW, down: true });
        assert_ne!(g.build_tic().unwrap().forwardmove, 0);
        g.input.post(Event::Key { code: keys::UPARROW, down: false });
        assert_eq!(g.build_tic().unwrap().forwardmove, 0);
    }
}
