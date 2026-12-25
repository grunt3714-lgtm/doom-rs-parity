//! The text over the view (`hu_stuff.c`, `hu_lib.c`), for one player: the
//! message in the first line, and the title of the level, which belongs to the
//! automap. Nobody can chat, but the original also erases the chat's line.

use crate::{
    game::{Game, GameMode, TICRATE},
    render::Window,
    strings::BEX_STRINGS,
    video::{self, Patch, WIDTH},
    wad::Wad,
};

/// `HU_FONTSTART`; the font ends with `_`.
const FONTSTART: u8 = b'!';
const FONTSIZE: usize = (b'_' - FONTSTART + 1) as usize;

const HU_MAXLINELENGTH: usize = 80;

/// How long a message stays.
const HU_MSGTIMEOUT: i32 = 4 * TICRATE;

/// `hu_textline_t`
#[derive(Debug, Clone, Default)]
struct Line {
    text: Vec<u8>,
    /// `needsupdate`: in how many frames the border is still to be drawn over
    /// the line.
    stale: i32,
}

impl Line {
    fn set(&mut self, text: &str) {
        self.text = text.bytes().take(HU_MAXLINELENGTH).collect();
        self.stale = 4;
    }
}

/// The state of the texts. A new level resets all but the counter.
#[derive(Debug, Clone, Default)]
pub struct Messages {
    /// `message_on`, and for how many tics.
    on: bool,
    counter: i32,
    /// `message_dontfuckwithme`: the next message is shown in any case.
    pub force: bool,
    /// `message_nottobefuckedwith`: no other message takes the place of this one.
    keep: bool,
    message: Line,
    chat: Line,
    title: Line,
    /// Whether the message, and the chat, were on in the last frame (`laston`).
    message_was_on: bool,
    chat_was_on: bool,
}

impl Game {
    /// `HU_Start`: with every new level.
    pub(crate) fn start_messages(&mut self) {
        let empty = Line {
            text: Vec::new(),
            stale: 1,
        };
        let mut title = empty.clone();
        let name = self.level_title();
        if !name.is_empty() {
            title.set(name);
        }
        self.messages = Messages {
            on: false,
            counter: self.messages.counter,
            force: false,
            keep: false,
            message: empty.clone(),
            chat: empty,
            title,
            message_was_on: true,
            chat_was_on: true,
        };
    }

    /// `HU_TITLE`, `HU_TITLE2`
    fn level_title(&self) -> &str {
        let key = match self.mode {
            GameMode::Commercial => format!("HUSTR_{}", self.map),
            _ => format!("HUSTR_E{}M{}", self.episode, self.map),
        };
        let name = BEX_STRINGS.iter().find(|(k, _)| *k == key);
        // Levels after the last one that has a name.
        name.map_or("", |(_, name)| self.defs.strings.get(name))
    }

    /// `HU_Ticker`
    pub(crate) fn message_ticker(&mut self) {
        let hud = &mut self.messages;
        if hud.counter != 0 {
            hud.counter -= 1;
            if hud.counter == 0 {
                hud.on = false;
                hud.keep = false;
            }
        }
        // Until it can be shown, a message waits.
        if !hud.force && (hud.keep || !self.menu.show_messages) {
            return;
        }
        if let Some(message) = self.players[self.shown].message.take() {
            hud.message.set(&message);
            hud.on = true;
            hud.counter = HU_MSGTIMEOUT;
            hud.keep = std::mem::take(&mut hud.force);
        }
    }
}

impl Messages {
    /// The last message once more (`HU_Responder`).
    pub(crate) fn show_again(&mut self) {
        self.on = true;
        self.counter = HU_MSGTIMEOUT;
    }
}

/// `hu_font`
#[derive(Debug, Clone)]
pub struct Font([usize; FONTSIZE]);

impl Font {
    pub fn new(wad: &Wad) -> Result<Font, String> {
        let mut lumps = [0; FONTSIZE];
        for (i, lump) in lumps.iter_mut().enumerate() {
            *lump = wad.get_num_for_name(&format!("STCFN{:03}", usize::from(FONTSTART) + i))?;
        }
        Ok(Font(lumps))
    }

    /// Of the first letter.
    pub(crate) fn height(&self, wad: &Wad) -> Result<i32, String> {
        Ok(Patch::new(wad.lump(self.0[0])?).height())
    }

    /// From one line to the next.
    fn line_height(&self, wad: &Wad) -> Result<i32, String> {
        Ok(self.height(wad)? + 1)
    }

    /// `M_StringWidth`
    pub(crate) fn width(&self, wad: &Wad, text: &[u8]) -> Result<i32, String> {
        let mut width = 0;
        for &c in text {
            width += self.glyph(wad, c)?.map_or(4, |patch| patch.width());
        }
        Ok(width)
    }

    /// `M_WriteText`, for one line.
    pub(crate) fn write(
        &self,
        wad: &Wad,
        screen: &mut [u8],
        (mut x, y): (i32, i32),
        text: &[u8],
    ) -> Result<(), String> {
        for &c in text {
            let Some(patch) = self.glyph(wad, c)? else {
                x += 4;
                continue;
            };
            if x + patch.width() > WIDTH as i32 {
                break;
            }
            video::draw_patch(screen, x, y, patch)?;
            x += patch.width();
        }
        Ok(())
    }

    /// The picture of a letter, if it has one. Small letters look like capitals.
    pub(crate) fn glyph<'a>(&self, wad: &'a Wad, letter: u8) -> Result<Option<Patch<'a>>, String> {
        let index = letter.to_ascii_uppercase().checked_sub(FONTSTART);
        let lump = index.and_then(|i| self.0.get(usize::from(i)));
        lump.map(|&lump| wad.lump(lump).map(Patch::new)).transpose()
    }

    /// `HUlib_drawTextLine`
    fn draw(&self, wad: &Wad, screen: &mut [u8], y: i32, text: &[u8]) -> Result<(), String> {
        let mut x = 0;
        for &c in text {
            if let Some(patch) = self.glyph(wad, c)? {
                if x + patch.width() > WIDTH as i32 {
                    break;
                }
                video::draw_patch(screen, x, y, patch)?;
                x += patch.width();
            } else {
                x += 4;
                if x >= WIDTH as i32 {
                    break;
                }
            }
        }
        Ok(())
    }

    /// `HU_Drawer`, without the automap's title.
    pub(crate) fn draw_message(&self, game: &Game, screen: &mut [u8]) -> Result<(), String> {
        if game.messages.on {
            self.draw(&game.wad, screen, 0, &game.messages.message.text)?;
        }
        Ok(())
    }

    /// The part of `HU_Drawer` for the automap.
    pub fn draw_title(&self, game: &Game, screen: &mut [u8]) -> Result<(), String> {
        let y = 168 - self.line_height(&game.wad)?;
        self.draw(&game.wad, screen, y, &game.messages.title.text)
    }

    /// `HU_Erase`: puts the border back where a text was. `erase` is
    /// `R_VideoErase`, with an offset and a number of pixels.
    pub(crate) fn erase(
        &self,
        game: &mut Game,
        view: Window,
        mut erase: impl FnMut(usize, usize),
    ) -> Result<(), String> {
        let height = self.line_height(&game.wad)?;
        let hud = &mut game.messages;
        if hud.message_was_on && !hud.on {
            hud.message.stale = 4;
        }
        hud.message_was_on = hud.on;
        if std::mem::take(&mut hud.chat_was_on) {
            hud.chat.stale = 4;
        }

        let lines = [
            (0, &mut hud.message),
            (height, &mut hud.chat),
            (168 - height, &mut hud.title),
        ];
        for (top, line) in lines {
            if line.stale == 0 {
                continue;
            }
            line.stale -= 1;
            // On the automap there is no border.
            if view.x == 0 || game.automap.active {
                continue;
            }
            for y in top..top + height {
                let row = y as usize * WIDTH;
                if y < view.y || y >= view.y + view.height {
                    erase(row, WIDTH);
                } else {
                    let side = view.x as usize;
                    erase(row, side);
                    erase(row + side + view.columns as usize, side);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::tests::{room, PLAYER},
        video::tests::picture,
        wad::tests::build,
    };

    /// Every character is one pixel wide and high, in its own colour.
    fn font() -> (Font, Wad) {
        let lumps: Vec<(String, Vec<u8>)> = (b'!'..=b'_')
            .map(|c| (format!("STCFN{c:03}"), picture((1, 1), (0, 0), &[&[(0, &[c])]])))
            .collect();
        let lumps: Vec<(&[u8], &[u8])> =
            lumps.iter().map(|(n, p)| (n.as_bytes(), &p[..])).collect();
        let wad = Wad::new(build(b"IWAD", &lumps)).unwrap();
        (Font::new(&wad).unwrap(), wad)
    }

    #[test]
    fn text_is_in_capitals_and_ends_at_the_edge() {
        let (font, wad) = font();
        let mut screen = vec![0; WIDTH * 200];
        font.draw(&wad, &mut screen, 1, b"a b~C").unwrap();
        assert_eq!(screen[WIDTH..WIDTH + 12], *b"A\0\0\0\0B\0\0\0\0C\0");
        // After 79 gaps of 4 pixels there is room for 4 letters.
        font.draw(&wad, &mut screen, 2, &[&[b' '; 79][..], b"abcdef"].concat()).unwrap();
        assert_eq!(screen[2 * WIDTH + 315..3 * WIDTH + 1], *b"\0ABCD\0");
    }

    #[test]
    fn a_message_stays_for_four_seconds() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        assert_eq!(g.messages.title.text, b"E1M1: Hangar");
        g.players[g.who].message = Some("x".repeat(99));
        g.message_ticker();
        assert_eq!(g.messages.message.text.len(), HU_MAXLINELENGTH);
        let tics = (1..).find(|_| {
            g.message_ticker();
            !g.messages.on
        });
        assert_eq!(tics, Some(HU_MSGTIMEOUT));
    }

    #[test]
    fn the_border_is_drawn_over_an_old_message_in_four_frames() {
        let (font, wad) = font();
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.wad = wad;
        let view = Window {
            x: 16,
            y: 1,
            columns: 288,
            width: 288,
            height: 144,
        };
        let mut frames = Vec::new();
        for _ in 0..6 {
            let mut erased = Vec::new();
            font.erase(&mut g, view, |at, n| erased.push((at, n))).unwrap();
            // Only the message's two rows.
            erased.retain(|&(at, _)| at < 2 * WIDTH);
            frames.push(erased);
        }
        let expected = [(0, WIDTH), (WIDTH, 16), (WIDTH + 304, 16)];
        assert!(frames[..4].iter().all(|f| *f == expected));
        assert!(frames[4..].iter().all(Vec::is_empty));
    }
}
