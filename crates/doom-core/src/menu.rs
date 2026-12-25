//! The menus (`m_menu.c`): what the keys and the mouse do in them, and their
//! pictures. The settings are here, too.

use crate::{
    game::{Game, GameMode, GameState},
    input::{keys, Event},
    messages::Font,
    savegame::{SAVESLOTS, SAVESTRINGSIZE},
    sounds::*,
    stop::Stop,
    strings::*,
    sound::SoundOrigin,
    video::{self, Patch, HEIGHT, WIDTH},
    view::SCREENBLOCKS,
};

const SKULLXOFF: i32 = -32;
const LINEHEIGHT: i32 = 16;

/// `key_menu_confirm` and `key_menu_abort`
const KEY_CONFIRM: i32 = b'y' as i32;
const KEY_ABORT: i32 = b'n' as i32;
const KEY_DECSCREEN: i32 = b'-' as i32;
const KEY_INCSCREEN: i32 = b'=' as i32;

/// So far the mouse has to go for the skull to move, and then so many tics
/// pass before it moves again.
const MOUSE_STEP: i32 = 30;
const MOUSE_WAIT: i32 = 5;
const BUTTON_WAIT: i32 = 15;

/// The sizes of the buffers that the texts are written to, with their ends.
const PROMPT_SIZE: usize = 90;
const QUIT_SIZE: usize = 160;
const LINE_SIZE: usize = 80;

const GAMMA_MESSAGES: [&str; 5] = [GAMMALVL0, GAMMALVL1, GAMMALVL2, GAMMALVL3, GAMMALVL4];

const QUIT_SOUNDS: [i32; 8] = [
    SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK,
];
const QUIT_SOUNDS_2: [i32; 8] = [
    SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK,
];

/// What an item or an answer does: with the number of the item, 0 or 1 for a
/// slider that goes left or right, or the key.
type Routine = fn(&mut Game, i32) -> Result<(), Stop>;

/// `menuitem_t`
#[derive(Clone, Copy)]
struct Item {
    status: Status,
    /// Its picture, if it has one.
    name: &'static str,
    routine: Option<Routine>,
    /// The key that goes to it.
    key: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    /// The skull passes over it.
    Gap,
    Choice,
    Slider,
}

const fn choice(name: &'static str, routine: Routine, key: u8) -> Item {
    Item { status: Status::Choice, name, routine: Some(routine), key }
}

const fn slider(name: &'static str, routine: Routine, key: u8) -> Item {
    Item { status: Status::Slider, name, routine: Some(routine), key }
}

const GAP: Item = Item { status: Status::Gap, name: "", routine: None, key: 0 };

const QUIT_ITEM: Item = choice("M_QUITG", Game::menu_quit, b'q');
#[rustfmt::skip]
const MAIN: [Item; 6] = [
    choice("M_NGAME", Game::menu_new_game, b'n'),
    choice("M_OPTION", Game::menu_options, b'o'),
    choice("M_LOADG", Game::menu_load, b'l'),
    choice("M_SAVEG", Game::menu_save, b's'),
    choice("M_RDTHIS", Game::menu_read_this, b'r'),
    QUIT_ITEM,
];
/// DOOM II has nothing to read.
const MAIN_2: [Item; 5] = [MAIN[0], MAIN[1], MAIN[2], MAIN[3], QUIT_ITEM];
const EPISODES: [Item; 4] = [
    choice("M_EPI1", Game::menu_episode, b'k'),
    choice("M_EPI2", Game::menu_episode, b't'),
    choice("M_EPI3", Game::menu_episode, b'i'),
    choice("M_EPI4", Game::menu_episode, b't'),
];
const SKILLS: [Item; 5] = [
    choice("M_JKILL", Game::menu_skill, b'i'),
    choice("M_ROUGH", Game::menu_skill, b'h'),
    choice("M_HURT", Game::menu_skill, b'h'),
    choice("M_ULTRA", Game::menu_skill, b'u'),
    choice("M_NMARE", Game::menu_skill, b'n'),
];
/// The last of `SKILLS`.
const NIGHTMARE_ITEM: i32 = 4;
const OPTIONS: [Item; 8] = [
    choice("M_ENDGAM", Game::menu_end_game, b'e'),
    choice("M_MESSG", Game::menu_messages, b'm'),
    choice("M_DETAIL", Game::menu_detail, b'g'),
    slider("M_SCRNSZ", Game::menu_screen_size, b's'),
    GAP,
    slider("M_MSENS", Game::menu_sensitivity, b'm'),
    GAP,
    choice("M_SVOL", Game::menu_sound, b's'),
];
const READ_1: [Item; 1] = [choice("", Game::menu_read_this_2, 0)];
const READ_1_COMMERCIAL: [Item; 1] = [choice("", Game::menu_finish_reading, 0)];
const READ_2: [Item; 1] = [choice("", Game::menu_finish_reading, 0)];
const VOLUMES: [Item; 4] = [
    slider("M_SFXVOL", Game::menu_sfx_volume, b's'),
    GAP,
    slider("M_MUSVOL", Game::menu_music_volume, b'm'),
    GAP,
];
const LOAD: [Item; SAVESLOTS] = [
    choice("", Game::menu_load_select, b'1'),
    choice("", Game::menu_load_select, b'2'),
    choice("", Game::menu_load_select, b'3'),
    choice("", Game::menu_load_select, b'4'),
    choice("", Game::menu_load_select, b'5'),
    choice("", Game::menu_load_select, b'6'),
];
const SAVE: [Item; SAVESLOTS] = [
    choice("", Game::menu_save_select, b'1'),
    choice("", Game::menu_save_select, b'2'),
    choice("", Game::menu_save_select, b'3'),
    choice("", Game::menu_save_select, b'4'),
    choice("", Game::menu_save_select, b'5'),
    choice("", Game::menu_save_select, b'6'),
];

/// The menus (`menu_t`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Main,
    Episode,
    NewGame,
    Options,
    Read1,
    Read2,
    Sound,
    Load,
    Save,
}

impl Page {
    /// How many there are.
    const COUNT: usize = 9;

    /// The items, in this DOOM (`M_Init`).
    fn items(self, mode: GameMode) -> &'static [Item] {
        let commercial = mode == GameMode::Commercial;
        match self {
            Page::Main if commercial => &MAIN_2,
            Page::Main => &MAIN,
            // The fourth came with "The Ultimate DOOM".
            Page::Episode if mode == GameMode::Retail => &EPISODES,
            Page::Episode => &EPISODES[..3],
            Page::NewGame => &SKILLS,
            Page::Options => &OPTIONS,
            Page::Read1 if commercial => &READ_1_COMMERCIAL,
            Page::Read1 => &READ_1,
            Page::Read2 => &READ_2,
            Page::Sound => &VOLUMES,
            Page::Load => &LOAD,
            Page::Save => &SAVE,
        }
    }

    /// Where the first item is.
    fn place(self, mode: GameMode) -> (i32, i32) {
        let commercial = mode == GameMode::Commercial;
        match self {
            Page::Main if commercial => (97, 72),
            Page::Main => (97, 64),
            Page::Episode | Page::NewGame => (48, 63),
            Page::Options => (60, 37),
            Page::Read1 if commercial => (330, 165),
            Page::Read1 => (280, 185),
            Page::Read2 => (330, 175),
            Page::Sound => (80, 64),
            Page::Load | Page::Save => (80, 54),
        }
    }

    /// `prevMenu`: where backspace goes.
    fn previous(self, mode: GameMode) -> Option<Page> {
        match self {
            Page::Main => None,
            Page::NewGame if mode != GameMode::Commercial => Some(Page::Episode),
            Page::Read2 if mode == GameMode::Retail => None,
            Page::Read2 => Some(Page::Read1),
            Page::Sound => Some(Page::Options),
            _ => Some(Page::Main),
        }
    }
}

/// A text that waits for a key.
#[derive(Debug, Clone)]
struct Question {
    text: String,
    /// What the answer does.
    routine: Option<Routine>,
    /// Only yes, no, space and escape are answers.
    needs_input: bool,
}

/// The name of a game that is being typed.
#[derive(Debug, Clone)]
struct Typing {
    /// `saveSlot`
    slot: usize,
    /// `saveOldString`
    old: String,
}

/// The mouse in the menus: the static variables of `M_Responder`.
#[derive(Debug, Clone, Copy, Default)]
struct Mouse {
    /// `mousewait`: nothing happens before this time is over.
    wait: i32,
    x: i32,
    lastx: i32,
    y: i32,
    lasty: i32,
}

/// The variables of `m_menu.c`.
#[derive(Debug, Clone)]
pub struct Menu {
    /// `menuactive`
    pub active: bool,
    page: Page,
    /// `itemOn`
    item: usize,
    /// `lastOn` of each menu.
    last_on: [usize; Page::COUNT],
    /// `whichSkull` and `skullAnimCounter`
    skull: usize,
    skull_tics: i32,
    question: Option<Question>,
    /// `epi`, counted from 0.
    episode: i32,

    /// `savegamestrings`: the names of the saved games.
    names: [String; SAVESLOTS],
    /// Whether there was one when the names were read.
    loadable: [bool; SAVESLOTS],
    typing: Option<Typing>,
    /// `quickSaveSlot`
    quick_slot: QuickSlot,
    mouse: Mouse,

    /// `mouseSensitivity`: 0 to 9.
    pub sensitivity: i32,
    /// `showMessages`
    pub show_messages: bool,
    /// `detailLevel`
    low_detail: bool,
    /// `screenblocks`: 3 to 11.
    blocks: i32,
    /// `setsizeneeded`: the size of the view, from the next picture on.
    pub new_size: Option<(i32, bool)>,
    /// `sfxVolume` and `musicVolume`: 0 to 15.
    sfx_volume: i32,
    music_volume: i32,
    /// `usegamma`
    pub gamma: usize,
    /// The colours are to be set for the new `gamma`.
    pub new_gamma: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QuickSlot {
    None,
    /// The next one that is saved to.
    Pick,
    Slot(usize),
}

impl Default for Menu {
    /// `M_Init`, and the settings that the original starts with.
    fn default() -> Menu {
        let mut last_on = [0; Page::COUNT];
        // "Hurt me plenty."
        last_on[Page::NewGame as usize] = 2;
        Menu {
            active: false,
            page: Page::Main,
            item: 0,
            last_on,
            skull: 0,
            skull_tics: 10,
            question: None,
            episode: 0,
            names: Default::default(),
            loadable: [false; SAVESLOTS],
            typing: None,
            quick_slot: QuickSlot::None,
            mouse: Mouse::default(),
            sensitivity: 5,
            show_messages: true,
            low_detail: false,
            blocks: SCREENBLOCKS,
            new_size: None,
            sfx_volume: 8,
            music_volume: 8,
            gamma: 0,
            new_gamma: false,
        }
    }
}

impl Menu {
    /// `M_Ticker`: the skull blinks.
    pub(crate) fn tick(&mut self) {
        self.skull_tics -= 1;
        if self.skull_tics <= 0 {
            self.skull ^= 1;
            self.skull_tics = 8;
        }
    }

    /// `M_SetupNextMenu`
    fn show(&mut self, page: Page) {
        self.page = page;
        self.item = self.last_on[page as usize];
    }

    /// `M_StartMessage`
    fn ask(&mut self, text: &str, routine: Option<Routine>, needs_input: bool) {
        self.question = Some(Question { text: text.into(), routine, needs_input });
        self.active = true;
    }

    /// The menu keeps in mind where the skull was.
    fn leave_item(&mut self) {
        self.last_on[self.page as usize] = self.item;
    }

    /// The key that the mouse stands for, if it moves or a button is down.
    fn mouse_key(&mut self, now: i32, buttons: i32, dx: i32, dy: i32) -> Option<i32> {
        let m = &mut self.mouse;
        let mut key = None;
        let mut step = |at: &mut i32, last: &mut i32, by: i32, less: i32, more: i32| {
            *at = at.wrapping_add(by);
            let way = if *at < *last - MOUSE_STEP {
                (-MOUSE_STEP, less)
            } else if *at > *last + MOUSE_STEP {
                (MOUSE_STEP, more)
            } else {
                return;
            };
            *last += way.0;
            *at = *last;
            key = Some(way.1);
            m.wait = now + MOUSE_WAIT;
        };
        step(&mut m.y, &mut m.lasty, dy, keys::DOWNARROW, keys::UPARROW);
        step(&mut m.x, &mut m.lastx, dx, keys::LEFTARROW, keys::RIGHTARROW);
        for (button, meaning) in [(1, keys::ENTER), (2, keys::BACKSPACE)] {
            if buttons & button != 0 {
                key = Some(meaning);
                m.wait = now + BUTTON_WAIT;
            }
        }
        key
    }
}

/// `M_snprintf`: a text cut to the size of its buffer.
pub(crate) fn cut(mut text: String, size: usize) -> String {
    let mut end = text.len().min(size - 1);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text
}

/// `DEH_snprintf` for a format with one text in it.
fn fill_in(game: &Game, format: &str, text: &str, size: usize) -> Result<String, Stop> {
    let format = game.defs.strings.get_format(format);
    let Some((before, after)) = format.split_once("%s") else {
        return Stop::unported("a text without its %s");
    };
    if before.contains('%') || after.contains('%') {
        return Stop::unported("a text with more than one %");
    }
    Ok(cut(format!("{before}{text}{after}"), size))
}

/// The settings that are kept from one run to the next, with their names in the
/// original's `default.cfg` and their greatest values.
const SETTINGS: [(&str, i32); 7] = [
    ("mouse_sensitivity", 9),
    ("sfx_volume", 15),
    ("music_volume", 15),
    ("show_messages", 1),
    ("screenblocks", 11),
    ("detaillevel", 1),
    ("usegamma", GAMMA_MESSAGES.len() as i32 - 1),
];

impl Game {
    /// Every setting: its name and its value.
    pub fn settings(&self) -> impl Iterator<Item = (&'static str, i32)> {
        let m = &self.menu;
        let values = [
            m.sensitivity,
            m.sfx_volume,
            m.music_volume,
            i32::from(m.show_messages),
            m.blocks,
            i32::from(m.low_detail),
            m.gamma as i32,
        ];
        SETTINGS.into_iter().zip(values).map(|((name, _), value)| (name, value))
    }

    /// Changes a setting before the first frame. False if there is no such
    /// setting or it cannot have this value.
    pub fn set(&mut self, name: &str, value: i32) -> bool {
        let least = if name == "screenblocks" { 3 } else { 0 };
        let known = |&(n, most): &(&str, i32)| n == name && (least..=most).contains(&value);
        if !SETTINGS.iter().any(known) {
            return false;
        }
        let m = &mut self.menu;
        match name {
            "mouse_sensitivity" => m.sensitivity = value,
            "sfx_volume" => {
                m.sfx_volume = value;
                self.sfx_volume = value * 8;
            }
            "music_volume" => {
                m.music_volume = value;
                self.sound.set_music_volume(value * 8);
            }
            "show_messages" => m.show_messages = value != 0,
            "usegamma" => {
                m.gamma = value as usize;
                m.new_gamma = true;
            }
            _ => {
                if name == "screenblocks" {
                    m.blocks = value;
                } else {
                    m.low_detail = value != 0;
                }
                m.new_size = Some((m.blocks, m.low_detail));
            }
        }
        true
    }

    fn menu_noise(&mut self, sfx: i32) {
        self.start_sound(SoundOrigin::Nowhere, sfx);
    }

    /// `M_StartMessage` with one of the texts.
    fn menu_ask(&mut self, text: &str, routine: Option<Routine>) {
        let text = self.defs.strings.get(text);
        self.menu.ask(text, routine, routine.is_some());
    }

    /// `M_StartControlPanel`
    pub(crate) fn start_control_panel(&mut self) {
        if !self.menu.active {
            self.menu.active = true;
            self.menu.show(Page::Main);
        }
    }

    /// `M_Responder`: whether the menu took the event.
    pub(crate) fn menu_responder(&mut self, event: Event) -> Result<bool, Stop> {
        let (key, character) = match event {
            Event::Key { code, down: true } => (code, Some(code)),
            Event::Mouse { buttons, dx, dy }
                if self.menu.active && self.menu.mouse.wait < self.clock =>
            {
                match self.menu.mouse_key(self.clock, buttons, dx, dy) {
                    Some(key) => (key, None),
                    None => return Ok(false),
                }
            }
            _ => return Ok(false),
        };

        if self.menu.typing.is_some() {
            self.menu_type(key, character)?;
            return Ok(true);
        }
        if let Some(question) = self.menu.question.take() {
            let answers = [i32::from(b' '), keys::ESCAPE, KEY_CONFIRM, KEY_ABORT];
            if question.needs_input && !answers.contains(&key) {
                self.menu.question = Some(question);
                return Ok(false);
            }
            if let Some(routine) = question.routine {
                routine(self, key)?;
            }
            self.menu.active = false;
            self.menu_noise(SFX_SWTCHX);
            return Ok(true);
        }
        if !self.menu.active {
            return self.menu_function_key(key);
        }
        self.menu_key(key, character)
    }

    /// The keys that work without a menu.
    fn menu_function_key(&mut self, key: i32) -> Result<bool, Stop> {
        match key {
            // There they zoom.
            KEY_DECSCREEN | KEY_INCSCREEN if self.automap.active => return Ok(false),
            KEY_DECSCREEN | KEY_INCSCREEN => {
                self.menu_screen_size(i32::from(key == KEY_INCSCREEN))?;
                self.menu_noise(SFX_STNMOV);
            }
            keys::F1 => {
                self.start_control_panel();
                self.menu.page = match self.mode {
                    GameMode::Retail => Page::Read2,
                    _ => Page::Read1,
                };
                self.menu.item = 0;
                self.menu_noise(SFX_SWTCHN);
            }
            keys::F2 => {
                self.start_control_panel();
                self.menu_noise(SFX_SWTCHN);
                self.menu_save(0)?;
            }
            keys::F3 => {
                self.start_control_panel();
                self.menu_noise(SFX_SWTCHN);
                self.menu_load(0)?;
            }
            keys::F4 => {
                self.start_control_panel();
                self.menu.page = Page::Sound;
                self.menu.item = 0;
                self.menu_noise(SFX_SWTCHN);
            }
            keys::F5 => {
                self.menu_detail(0)?;
                self.menu_noise(SFX_SWTCHN);
            }
            keys::F6 => {
                self.menu_noise(SFX_SWTCHN);
                self.quick_save()?;
            }
            keys::F7 => {
                self.menu_noise(SFX_SWTCHN);
                self.menu_end_game(0)?;
            }
            keys::F8 => {
                self.menu_messages(0)?;
                self.menu_noise(SFX_SWTCHN);
            }
            keys::F9 => {
                self.menu_noise(SFX_SWTCHN);
                self.quick_load()?;
            }
            keys::F10 => {
                self.menu_noise(SFX_SWTCHN);
                self.menu_quit(0)?;
            }
            keys::F11 => {
                self.menu.gamma = (self.menu.gamma + 1) % GAMMA_MESSAGES.len();
                self.menu.new_gamma = true;
                self.tell(GAMMA_MESSAGES[self.menu.gamma]);
            }
            keys::ESCAPE => {
                self.start_control_panel();
                self.menu_noise(SFX_SWTCHN);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The keys in a menu. `character` is the key if it was one, and not the
    /// mouse.
    fn menu_key(&mut self, key: i32, character: Option<i32>) -> Result<bool, Stop> {
        let items = self.menu.page.items(self.mode);
        let item = items[self.menu.item];
        match key {
            keys::DOWNARROW | keys::UPARROW => loop {
                let step = if key == keys::DOWNARROW { 1 } else { items.len() - 1 };
                self.menu.item = (self.menu.item + step) % items.len();
                self.menu_noise(SFX_PSTOP);
                if items[self.menu.item].status != Status::Gap {
                    break;
                }
            },
            keys::LEFTARROW | keys::RIGHTARROW => {
                if let (Status::Slider, Some(routine)) = (item.status, item.routine) {
                    self.menu_noise(SFX_STNMOV);
                    routine(self, i32::from(key == keys::RIGHTARROW))?;
                }
            }
            keys::ENTER => {
                let empty = self.menu.page == Page::Load && !self.menu.loadable[self.menu.item];
                let Some(routine) = item.routine.filter(|_| !empty) else {
                    return Ok(true);
                };
                self.menu.leave_item();
                if item.status == Status::Slider {
                    routine(self, 1)?;
                    self.menu_noise(SFX_STNMOV);
                } else {
                    routine(self, self.menu.item as i32)?;
                    self.menu_noise(SFX_PISTOL);
                }
            }
            keys::ESCAPE => {
                self.menu.leave_item();
                self.menu.active = false;
                self.menu_noise(SFX_SWTCHX);
            }
            keys::BACKSPACE => {
                self.menu.leave_item();
                if let Some(page) = self.menu.page.previous(self.mode) {
                    self.menu.show(page);
                    self.menu_noise(SFX_SWTCHN);
                }
            }
            _ => {
                // To the next item with this letter. Some keys count as one
                // without a letter.
                let null_key = matches!(
                    key,
                    keys::PAUSE | keys::CAPSLOCK | keys::SCRLCK | keys::NUMLOCK
                );
                let character = character.unwrap_or(0);
                if character == 0 && !null_key {
                    return Ok(false);
                }
                let count = items.len();
                let on = self.menu.item;
                let next = (on + 1..count)
                    .chain(0..=on)
                    .find(|&i| i32::from(items[i].key) == character);
                let Some(next) = next else {
                    return Ok(false);
                };
                self.menu.item = next;
                self.menu_noise(SFX_PSTOP);
            }
        }
        Ok(true)
    }

    // ---- saved games ----

    /// The name of a saved game is typed.
    fn menu_type(&mut self, key: i32, character: Option<i32>) -> Result<(), Stop> {
        let Some(Typing { slot, old }) = self.menu.typing.clone() else {
            return Ok(());
        };
        let name = &mut self.menu.names[slot];
        match key {
            keys::BACKSPACE => _ = name.pop(),
            keys::ESCAPE => {
                *name = old;
                self.menu.typing = None;
            }
            keys::ENTER => {
                self.menu.typing = None;
                if !name.is_empty() {
                    self.do_save(slot);
                }
            }
            _ => {
                let character = character.and_then(|c| u8::try_from(c).ok()).unwrap_or(0);
                let letter = character.to_ascii_uppercase();
                let room = name.len() < SAVESTRINGSIZE - 1;
                if matches!(letter, b' '..=b'_') && room {
                    let width = Font::new(&self.wad)?.width(&self.wad, name.as_bytes())?;
                    if width < (SAVESTRINGSIZE as i32 - 2) * 8 {
                        name.push(char::from(letter));
                    }
                }
            }
        }
        Ok(())
    }

    /// `M_ReadSaveStrings`
    fn read_save_names(&mut self) {
        for (i, save) in self.saves.iter().take(SAVESLOTS).enumerate() {
            self.menu.names[i] = save.as_ref().map_or(EMPTYSTRING, |s| &s.description).into();
            self.menu.loadable[i] = save.is_some();
        }
    }

    fn menu_load(&mut self, _: i32) -> Result<(), Stop> {
        if self.netgame {
            self.menu_ask(LOADNET, None);
            return Ok(());
        }
        self.menu.show(Page::Load);
        self.read_save_names();
        Ok(())
    }

    fn menu_load_select(&mut self, slot: i32) -> Result<(), Stop> {
        self.load_game(slot as usize);
        self.menu.active = false;
        Ok(())
    }

    fn menu_save(&mut self, _: i32) -> Result<(), Stop> {
        if !self.usergame {
            self.menu_ask(SAVEDEAD, None);
        } else if self.gamestate == GameState::Level {
            self.menu.show(Page::Save);
            self.read_save_names();
        }
        Ok(())
    }

    fn menu_save_select(&mut self, slot: i32) -> Result<(), Stop> {
        let slot = slot as usize;
        let old = self.menu.names[slot].clone();
        if old == EMPTYSTRING {
            self.menu.names[slot].clear();
        }
        self.menu.typing = Some(Typing { slot, old });
        Ok(())
    }

    /// `M_DoSave`
    fn do_save(&mut self, slot: usize) {
        self.save_game(slot, self.menu.names[slot].clone());
        self.menu.active = false;
        if self.menu.quick_slot == QuickSlot::Pick {
            self.menu.quick_slot = QuickSlot::Slot(slot);
        }
    }

    /// `M_QuickSave`
    fn quick_save(&mut self) -> Result<(), Stop> {
        if !self.usergame {
            self.menu_noise(SFX_OOF);
            return Ok(());
        }
        if self.gamestate != GameState::Level {
            return Ok(());
        }
        let QuickSlot::Slot(slot) = self.menu.quick_slot else {
            self.start_control_panel();
            self.read_save_names();
            self.menu.show(Page::Save);
            self.menu.quick_slot = QuickSlot::Pick;
            return Ok(());
        };
        let text = fill_in(self, QSPROMPT, &self.menu.names[slot], PROMPT_SIZE)?;
        self.menu.ask(&text, Some(Game::quick_save_answer), true);
        Ok(())
    }

    fn quick_save_answer(&mut self, key: i32) -> Result<(), Stop> {
        if let (KEY_CONFIRM, QuickSlot::Slot(slot)) = (key, self.menu.quick_slot) {
            self.do_save(slot);
            self.menu_noise(SFX_SWTCHX);
        }
        Ok(())
    }

    /// `M_QuickLoad`
    fn quick_load(&mut self) -> Result<(), Stop> {
        if self.netgame {
            self.menu_ask(QLOADNET, None);
            return Ok(());
        }
        let QuickSlot::Slot(slot) = self.menu.quick_slot else {
            self.menu_ask(QSAVESPOT, None);
            return Ok(());
        };
        let text = fill_in(self, QLPROMPT, &self.menu.names[slot], PROMPT_SIZE)?;
        self.menu.ask(&text, Some(Game::quick_load_answer), true);
        Ok(())
    }

    fn quick_load_answer(&mut self, key: i32) -> Result<(), Stop> {
        if let (KEY_CONFIRM, QuickSlot::Slot(slot)) = (key, self.menu.quick_slot) {
            self.menu_load_select(slot as i32)?;
            self.menu_noise(SFX_SWTCHX);
        }
        Ok(())
    }

    // ---- a new game ----

    fn menu_new_game(&mut self, _: i32) -> Result<(), Stop> {
        self.menu.show(match self.mode {
            GameMode::Commercial => Page::NewGame,
            _ => Page::Episode,
        });
        Ok(())
    }

    fn menu_episode(&mut self, episode: i32) -> Result<(), Stop> {
        if self.mode == GameMode::Shareware && episode != 0 {
            self.menu_ask(SWSTRING, None);
            self.menu.show(Page::Read1);
        } else {
            self.menu.episode = episode;
            self.menu.show(Page::NewGame);
        }
        Ok(())
    }

    fn menu_skill(&mut self, skill: i32) -> Result<(), Stop> {
        if skill == NIGHTMARE_ITEM {
            self.menu_ask(NIGHTMARE, Some(Game::nightmare_answer));
        } else {
            self.defer_new_game(skill, self.menu.episode + 1, 1);
            self.menu.active = false;
        }
        Ok(())
    }

    fn nightmare_answer(&mut self, key: i32) -> Result<(), Stop> {
        if key == KEY_CONFIRM {
            self.defer_new_game(NIGHTMARE_ITEM, self.menu.episode + 1, 1);
            self.menu.active = false;
        }
        Ok(())
    }

    // ---- options ----

    fn menu_options(&mut self, _: i32) -> Result<(), Stop> {
        self.menu.show(Page::Options);
        Ok(())
    }

    fn menu_end_game(&mut self, _: i32) -> Result<(), Stop> {
        if self.usergame {
            self.menu_ask(ENDGAME, Some(Game::end_game_answer));
        } else {
            self.menu_noise(SFX_OOF);
        }
        Ok(())
    }

    fn end_game_answer(&mut self, key: i32) -> Result<(), Stop> {
        if key == KEY_CONFIRM {
            self.menu.leave_item();
            self.menu.active = false;
            self.start_title();
        }
        Ok(())
    }

    fn menu_messages(&mut self, _: i32) -> Result<(), Stop> {
        self.menu.show_messages = !self.menu.show_messages;
        self.tell(if self.menu.show_messages { MSGON } else { MSGOFF });
        self.messages.force = true;
        Ok(())
    }

    fn menu_detail(&mut self, _: i32) -> Result<(), Stop> {
        self.menu.low_detail = !self.menu.low_detail;
        self.menu.new_size = Some((self.menu.blocks, self.menu.low_detail));
        self.tell(if self.menu.low_detail { DETAILLO } else { DETAILHI });
        Ok(())
    }

    fn menu_screen_size(&mut self, way: i32) -> Result<(), Stop> {
        let menu = &mut self.menu;
        menu.blocks = (menu.blocks + way * 2 - 1).clamp(3, 11);
        menu.new_size = Some((menu.blocks, menu.low_detail));
        Ok(())
    }

    fn menu_sensitivity(&mut self, way: i32) -> Result<(), Stop> {
        self.menu.sensitivity = (self.menu.sensitivity + way * 2 - 1).clamp(0, 9);
        Ok(())
    }

    fn menu_sound(&mut self, _: i32) -> Result<(), Stop> {
        self.menu.show(Page::Sound);
        Ok(())
    }

    fn menu_sfx_volume(&mut self, way: i32) -> Result<(), Stop> {
        self.menu.sfx_volume = (self.menu.sfx_volume + way * 2 - 1).clamp(0, 15);
        self.sfx_volume = self.menu.sfx_volume * 8;
        Ok(())
    }

    fn menu_music_volume(&mut self, way: i32) -> Result<(), Stop> {
        self.menu.music_volume = (self.menu.music_volume + way * 2 - 1).clamp(0, 15);
        self.sound.set_music_volume(self.menu.music_volume * 8);
        Ok(())
    }

    // ---- help, and the end ----

    fn menu_read_this(&mut self, _: i32) -> Result<(), Stop> {
        self.menu.show(match self.mode {
            GameMode::Retail => Page::Read2,
            _ => Page::Read1,
        });
        Ok(())
    }

    fn menu_read_this_2(&mut self, _: i32) -> Result<(), Stop> {
        self.menu.show(Page::Read2);
        Ok(())
    }

    fn menu_finish_reading(&mut self, _: i32) -> Result<(), Stop> {
        self.menu.show(Page::Main);
        Ok(())
    }

    fn menu_quit(&mut self, _: i32) -> Result<(), Stop> {
        let messages = match self.mode {
            GameMode::Commercial => DOOM2_ENDMSG,
            _ => DOOM1_ENDMSG,
        };
        let message = messages[(self.gametic % 8) as usize];
        let message = self.defs.strings.get(message);
        let text = fill_in(self, &format!("%s\n\n{DOSY}"), message, QUIT_SIZE)?;
        self.menu.ask(&text, Some(Game::quit_answer), true);
        Ok(())
    }

    fn quit_answer(&mut self, key: i32) -> Result<(), Stop> {
        if key != KEY_CONFIRM {
            return Ok(());
        }
        let sounds = match self.mode {
            GameMode::Commercial => QUIT_SOUNDS_2,
            _ => QUIT_SOUNDS,
        };
        if !self.netgame {
            self.menu_noise(sounds[(self.gametic >> 2 & 7) as usize]);
        }
        Err(Stop::Quit)
    }
}

/// What the menus are drawn with.
struct Drawer<'a> {
    game: &'a Game,
    font: &'a Font,
    screen: &'a mut [u8],
}

/// `M_Drawer`: over everything else. Whether it was a page of help
/// (`inhelpscreens`).
pub(crate) fn draw(game: &Game, font: &Font, screen: &mut [u8]) -> Result<bool, String> {
    let menu = &game.menu;
    let mut drawer = Drawer { game, font, screen };
    if let Some(question) = &menu.question {
        drawer.question(question.text.as_bytes())?;
        return Ok(false);
    }
    if !menu.active {
        return Ok(false);
    }
    drawer.page()?;

    let (x, y) = menu.page.place(game.mode);
    for (item, row) in menu.page.items(game.mode).iter().zip(0..) {
        let name = game.defs.strings.get(item.name);
        // The first lump of the game data is no picture.
        let there = !name.is_empty() && game.wad.check_num_for_name(name).is_some_and(|n| n > 0);
        if there {
            drawer.patch(x, y + LINEHEIGHT * row, item.name)?;
        }
    }
    let skull = ["M_SKULL1", "M_SKULL2"][menu.skull];
    drawer.patch(x + SKULLXOFF, y - 5 + menu.item as i32 * LINEHEIGHT, skull)?;
    Ok(matches!(menu.page, Page::Read1 | Page::Read2))
}

impl Drawer<'_> {
    fn patch(&mut self, x: i32, y: i32, name: &str) -> Result<(), String> {
        let name = self.game.defs.strings.get(name);
        let patch = Patch::new(self.game.wad.lump_by_name(name)?);
        video::draw_patch(self.screen, x, y, patch)
    }

    /// `M_WriteText`, for one line.
    fn text(&mut self, x: i32, y: i32, text: &[u8]) -> Result<(), String> {
        self.font.write(&self.game.wad, self.screen, (x, y), text)
    }

    /// A question in the middle of the screen, line by line.
    fn question(&mut self, text: &[u8]) -> Result<(), String> {
        let wad = &self.game.wad;
        let height = self.font.height(wad)?;
        let breaks = text.iter().filter(|&&c| c == b'\n').count() as i32;
        let mut y = HEIGHT as i32 / 2 - height * (breaks + 1) / 2;
        let mut rest = text;
        while !rest.is_empty() {
            let end = rest.iter().position(|&c| c == b'\n');
            let line = &rest[..end.unwrap_or(rest.len()).min(LINE_SIZE - 1)];
            rest = &rest[end.map_or(line.len(), |end| end + 1)..];
            let x = WIDTH as i32 / 2 - self.font.width(wad, line)? / 2;
            self.text(x, y, line)?;
            y += height;
        }
        Ok(())
    }

    /// What a menu has besides its items (`routine` of `menu_t`).
    fn page(&mut self) -> Result<(), String> {
        let menu = &self.game.menu;
        let (x, y) = menu.page.place(self.game.mode);
        match menu.page {
            Page::Main => self.patch(94, 2, "M_DOOM"),
            Page::Episode => self.patch(54, 38, "M_EPISOD"),
            Page::NewGame => {
                self.patch(96, 14, "M_NEWG")?;
                self.patch(54, 38, "M_SKILL")
            }
            Page::Options => {
                self.patch(108, 15, "M_OPTTTL")?;
                let detail = if menu.low_detail { "M_GDLOW" } else { "M_GDHIGH" };
                self.patch(x + 175, y + LINEHEIGHT * 2, detail)?;
                let messages = if menu.show_messages { "M_MSGON" } else { "M_MSGOFF" };
                self.patch(x + 120, y + LINEHEIGHT, messages)?;
                self.slider(x, y + LINEHEIGHT * 6, 10, menu.sensitivity)?;
                self.slider(x, y + LINEHEIGHT * 4, 9, menu.blocks - 3)
            }
            Page::Read1 if self.game.mode == GameMode::Commercial => self.patch(0, 0, "HELP"),
            Page::Read1 => self.patch(0, 0, "HELP2"),
            Page::Read2 => self.patch(0, 0, "HELP1"),
            Page::Sound => {
                self.patch(60, 38, "M_SVOL")?;
                self.slider(x, y + LINEHEIGHT, 16, menu.sfx_volume)?;
                self.slider(x, y + LINEHEIGHT * 3, 16, menu.music_volume)
            }
            Page::Load => {
                self.patch(72, 28, "M_LOADG")?;
                self.saved_games(x, y)
            }
            Page::Save => {
                self.patch(72, 28, "M_SAVEG")?;
                self.saved_games(x, y)?;
                let Some(Typing { slot, .. }) = menu.typing else {
                    return Ok(());
                };
                let width = self.font.width(&self.game.wad, menu.names[slot].as_bytes())?;
                self.text(x + width, y + LINEHEIGHT * slot as i32, b"_")
            }
        }
    }

    fn saved_games(&mut self, x: i32, y: i32) -> Result<(), String> {
        let game = self.game;
        for (name, i) in game.menu.names.iter().zip(0..) {
            let y = y + LINEHEIGHT * i;
            // `M_DrawSaveLoadBorder`
            self.patch(x - 8, y + 7, "M_LSLEFT")?;
            for i in 0..24 {
                self.patch(x + 8 * i, y + 7, "M_LSCNTR")?;
            }
            self.patch(x + 8 * 24, y + 7, "M_LSRGHT")?;
            self.text(x, y, name.as_bytes())?;
        }
        Ok(())
    }

    /// `M_DrawThermo`
    fn slider(&mut self, x: i32, y: i32, width: i32, dot: i32) -> Result<(), String> {
        self.patch(x, y, "M_THERML")?;
        for i in 1..=width {
            self.patch(x + 8 * i, y, "M_THERMM")?;
        }
        self.patch(x + 8 * (width + 1), y, "M_THERMR")?;
        self.patch(x + 8 + dot * 8, y, "M_THERMO")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    fn play() -> Game {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g
    }

    /// Whether the menu took the key.
    fn press(g: &mut Game, code: i32) -> bool {
        g.menu_responder(Event::Key { code, down: true }).unwrap()
    }

    #[test]
    fn the_skull_goes_around_and_over_gaps() {
        let mut g = play();
        assert!(!press(&mut g, keys::DOWNARROW), "no menu is open");
        press(&mut g, keys::F4);
        assert_eq!((g.menu.active, g.menu.item), (true, 0));
        for expected in [2, 0] {
            assert!(press(&mut g, keys::DOWNARROW));
            assert_eq!(g.menu.item, expected);
        }
        press(&mut g, keys::RIGHTARROW);
        assert_eq!(g.sfx_volume, 9 * 8);
        press(&mut g, keys::ESCAPE);
        assert!(!g.menu.active);
    }

    #[test]
    fn a_quick_save_asks_once_it_has_a_place() {
        let mut g = play();
        press(&mut g, keys::F6);
        assert_eq!(g.menu.page, Page::Save);
        g.menu.names[2] = "HERE".into();
        g.menu.item = 2;
        press(&mut g, keys::ENTER);
        press(&mut g, keys::ENTER);
        assert_eq!((g.save_slot, g.save_description.as_str()), (2, "HERE"));
        assert!(!g.menu.active);

        g.save_description.clear();
        press(&mut g, keys::F6);
        assert!(!press(&mut g, i32::from(b'x')), "that is no answer");
        assert!(press(&mut g, i32::from(b'n')));
        assert_eq!(g.save_description, "");
        press(&mut g, keys::F6);
        press(&mut g, i32::from(b'y'));
        assert_eq!(g.save_description, "HERE");
    }

    #[test]
    fn the_view_has_a_smallest_and_a_largest_size() {
        let mut g = play();
        for (key, size) in [(KEY_DECSCREEN, 3), (KEY_INCSCREEN, 11)] {
            (0..12).for_each(|_| _ = press(&mut g, key));
            assert_eq!(g.menu.new_size, Some((size, false)));
        }
    }

    #[test]
    fn settings_are_set_by_their_names() {
        let mut g = play();
        let before: Vec<_> = g.settings().collect();
        for (name, value) in &before {
            assert!(g.set(name, *value), "{name}");
        }
        assert_eq!(g.settings().collect::<Vec<_>>(), before);
        assert!(g.set("sfx_volume", 3) && g.set("usegamma", 2) && g.set("show_messages", 0));
        assert!(!g.set("sfx_volume", 16) && !g.set("screenblocks", 2) && !g.set("name", 1));
        let after: Vec<_> = g.settings().map(|(_, value)| value).collect();
        assert_eq!((after[1], after[3], after[6], g.sfx_volume), (3, 0, 2, 24));
    }
}
