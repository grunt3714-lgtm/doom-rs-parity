//! What the player sees (`D_Display` in `d_main.c`): the view, the border
//! around it, the status bar and the messages in the original's order, and the
//! melt when the picture changes completely. The menus and the automap are not
//! ported yet.

use crate::{
    finale,
    game::{Game, GameMode, GameState},
    messages::Font,
    render::Renderer,
    stats_screen,
    status::{StatusPics, ST_HEIGHT},
    stop::Stop,
    tables::GAMMATABLE,
    video::{self, Patch, HEIGHT, WIDTH},
    wad::Wad,
    wipe::Melt,
};

/// Rows above the status bar.
const VIEW_ROWS: usize = HEIGHT - ST_HEIGHT;

/// How often the border is drawn again after a change: one for each of the
/// pages that the original once had.
const BORDER_FRAMES: i32 = 3;

/// The screen and what draws on it.
#[derive(Debug, Clone)]
pub struct Display {
    renderer: Renderer,
    status: StatusPics,
    font: Font,
    /// The 320x200 pixels (`I_VideoBuffer`).
    pub screen: Vec<u8>,
    /// The colours: red, green and blue of each.
    pub palette: [u8; 768],
    /// `usegamma`
    gamma: usize,
    /// `background_buffer`: the border, if the view has one.
    background: Option<Vec<u8>>,
    /// `R_SetViewSize`: the size of the view from the next frame on.
    new_size: Option<(i32, bool)>,
    /// `oldgamestate`: what the last frame showed. `None` starts everything
    /// anew.
    old_state: Option<GameState>,
    /// `wipegamestate`: the same, for the melt.
    wipe_state: GameState,
    /// `borderdrawcount`
    border_frames: i32,
    /// Whether the last view covered the status bar.
    fullscreen: bool,
    melt: Option<Melt>,
}

impl Display {
    /// `blocks` (3 to 11) is the size of the view, `screenblocks`.
    pub fn new(wad: &Wad, blocks: i32, low_detail: bool) -> Result<Display, String> {
        let mut display = Display {
            renderer: Renderer::new(wad, blocks, low_detail)?,
            status: StatusPics::new(wad)?,
            font: Font::new(wad)?,
            screen: vec![0; WIDTH * HEIGHT],
            palette: [0; 768],
            gamma: 0,
            background: None,
            new_size: None,
            old_state: None,
            wipe_state: GameState::DemoScreen,
            border_frames: 0,
            fullscreen: false,
            melt: None,
        };
        display.set_palette(wad, 0)?;
        Ok(display)
    }

    /// `R_SetViewSize`
    pub fn set_view_size(&mut self, blocks: i32, low_detail: bool) {
        self.new_size = Some((blocks, low_detail));
    }

    /// Whether the screen melts. The game stands still until it is over.
    pub fn is_melting(&self) -> bool {
        self.melt.is_some()
    }

    /// `wipe_ScreenWipe`: one frame of the melt.
    pub fn melt(&mut self) {
        if self.melt.as_mut().is_some_and(|m| m.step(&mut self.screen)) {
            self.melt = None;
        }
    }

    /// `I_SetPalette`, with one of the palettes in the game data.
    fn set_palette(&mut self, wad: &Wad, palette: usize) -> Result<(), String> {
        let lump = wad.lump_by_name("PLAYPAL")?;
        for (i, color) in self.palette.iter_mut().enumerate() {
            let value = lump.at((palette * 768 + i) as isize);
            *color = GAMMATABLE[self.gamma][usize::from(value)] & !3;
        }
        Ok(())
    }

    /// `D_Display`: draws the state of the game. If that starts a melt, this
    /// picture is its end, and the screen still shows the last one.
    pub fn draw(&mut self, game: &mut Game) -> Result<(), Stop> {
        if let Some((blocks, low_detail)) = self.new_size.take() {
            self.renderer.set_view_size(blocks, low_detail);
            self.old_state = None;
            self.border_frames = BORDER_FRAMES;
        }

        let state = game.gamestate;
        // A level that starts anew melts, too.
        let wipe = std::mem::take(&mut game.force_wipe) || state != self.wipe_state;
        let start = wipe.then(|| self.screen.clone());

        match state {
            GameState::Level => self.draw_level(game, wipe)?,
            GameState::Intermission => stats_screen::draw(game, &mut self.screen)?,
            GameState::Finale => {
                finale::draw(game, &self.font, &self.renderer, &mut self.screen)?;
            },
            GameState::DemoScreen => return Stop::unported("D_PageDrawer"),
        }
        if state != GameState::Level && self.old_state != Some(state) {
            self.set_palette(&game.wad, 0)?;
        }
        self.old_state = Some(state);
        self.wipe_state = state;

        if game.paused {
            let view = self.renderer.window();
            let x = view.x + (view.width - 68) / 2;
            let pause = Patch::new(game.wad.lump_by_name("M_PAUSE")?);
            video::draw_patch(&mut self.screen, x, view.y + 4, pause)?;
        }

        if let Some(start) = start {
            let end = std::mem::replace(&mut self.screen, start.clone());
            self.melt = Some(Melt::new(start, end, &mut game.random));
        }
        Ok(())
    }

    fn draw_level(&mut self, game: &mut Game, wipe: bool) -> Result<(), String> {
        let view = self.renderer.window();
        let (screen, background) = (&mut self.screen, &self.background);
        self.font.erase(game, view, |at, count| {
            video_erase(screen, background, at, count);
        })?;

        let fullscreen = view.height == HEIGHT as i32;
        let refresh = wipe || (!fullscreen && self.fullscreen);
        if let Some(palette) = game.status.new_palette(&game.player) {
            self.set_palette(&game.wad, palette)?;
        }
        self.status.draw(game, &mut self.screen, !fullscreen, refresh)?;
        self.fullscreen = fullscreen;

        self.renderer.render_player_view(game, &mut self.screen)?;
        self.font.draw_message(game, &mut self.screen)?;

        if self.old_state != Some(GameState::Level) {
            self.border_frames = BORDER_FRAMES;
            self.fill_back_screen(game)?;
        }
        if view.width != WIDTH as i32 && self.border_frames != 0 {
            self.draw_view_border();
            self.border_frames -= 1;
        }
        Ok(())
    }

    /// `R_FillBackScreen`: a pattern with a bevelled edge around the view.
    fn fill_back_screen(&mut self, game: &Game) -> Result<(), String> {
        let view = self.renderer.window();
        if view.width == WIDTH as i32 {
            self.background = None;
            return Ok(());
        }
        let wad = &game.wad;
        let flat = wad.lump_by_name(match game.mode {
            GameMode::Commercial => "GRNROCK",
            _ => "FLOOR7_2",
        })?;
        let mut back: Vec<u8> = (0..VIEW_ROWS * WIDTH)
            .map(|i| flat.at((((i / WIDTH) & 63) * 64 + (i % WIDTH & 63)) as isize))
            .collect();

        let (left, top) = (view.x, view.y);
        let (right, bottom) = (left + view.width, top + view.height);
        let (across, down) = ((8, 0), (0, 8));
        let (wide, high) = ((view.width + 7) / 8, (view.height + 7) / 8);
        // The first place of each picture, the way to the next, and how many.
        let edges = [
            ("brdr_t", (left, top - 8), across, wide),
            ("brdr_b", (left, bottom), across, wide),
            ("brdr_l", (left - 8, top), down, high),
            ("brdr_r", (right, top), down, high),
            ("brdr_tl", (left - 8, top - 8), (0, 0), 1),
            ("brdr_tr", (right, top - 8), (0, 0), 1),
            ("brdr_bl", (left - 8, bottom), (0, 0), 1),
            ("brdr_br", (right, bottom), (0, 0), 1),
        ];
        for (name, (x, y), (dx, dy), count) in edges {
            let patch = Patch::new(wad.lump_by_name(name)?);
            for i in 0..count {
                video::draw_patch(&mut back, x + i * dx, y + i * dy, patch)?;
            }
        }
        self.background = Some(back);
        Ok(())
    }

    /// `R_DrawViewBorder`
    fn draw_view_border(&mut self) {
        let view = self.renderer.window();
        let height = view.height as usize;
        let top = (VIEW_ROWS - height) / 2;
        let side = (WIDTH - view.width as usize) / 2;
        let mut erase =
            |at, count| video_erase(&mut self.screen, &self.background, at, count);
        // The rows above with the left side of the first row of the view, the
        // right side of the last one with the rows below, and in between each
        // right side with the left side of the next row.
        erase(0, top * WIDTH + side);
        erase((height + top) * WIDTH - side, top * WIDTH + side);
        for row in 1..height {
            erase((top + row) * WIDTH - side, 2 * side);
        }
    }
}

/// `R_VideoErase`: puts a part of the border on the screen.
fn video_erase(screen: &mut [u8], background: &Option<Vec<u8>>, at: usize, count: usize) {
    if let Some(back) = background {
        screen[at..at + count].copy_from_slice(&back[at..at + count]);
    }
}
