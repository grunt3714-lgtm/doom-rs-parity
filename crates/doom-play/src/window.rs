//! The game in a window: when each frame is due, what the player did, and what
//! is seen and heard (`i_video.c`, `i_input.c`, `i_timer.c`).

use crate::{
    clock::{Clock, AHEAD},
    keys::{is_fullscreen_key, translate, Mouse},
    options::Options,
    sdl::{Picture, Sdl, SdlEvent, Speaker},
    Device,
};
use doom_core::{
    frames::Show,
    game::TICRATE,
    input::Event,
    mixer::SAMPLES_PER_TIC,
    video::{HEIGHT, WIDTH},
};
use std::{thread::sleep, time::Instant};

/// The rows of a picture whose pixels are squares: on the screens of that time
/// all 200 rows filled a height of 240.
const SHOWN_HEIGHT: i32 = 240;
/// How many times larger the window is at first.
const ZOOM: i32 = 3;

/// If more frames of samples than this wait, some are left out. That happens
/// after the program was stopped for a moment.
const TOO_MANY: f64 = 6.0;
/// Two numbers for each stereo sample.
const NUMBERS_PER_FRAME: usize = SAMPLES_PER_TIC * 2;
/// What is played before the first samples, so that they do not run out.
const SILENCE: usize = (SAMPLES_PER_TIC as f64 * (AHEAD - 1.0)) as usize * 2;

pub struct Window<'a> {
    sdl: &'a Sdl,
    picture: Picture<'a>,
    speaker: Option<Speaker<'a>>,

    start: Instant,
    clock: Clock,
    /// There is no time to show this frame.
    late: bool,

    mouse: Mouse,
    /// Whether the player wants to use the mouse at all.
    use_mouse: bool,
    /// Whether the pointer is hidden, and moves only the player.
    grabbed: bool,
    focused: bool,
    visible: bool,
    fullscreen: bool,
}

impl<'a> Window<'a> {
    pub fn open(sdl: &'a Sdl, title: &str, options: &Options) -> Result<Window<'a>, String> {
        let speaker = if options.sound {
            Some(Speaker::open(sdl, SAMPLES_PER_TIC as i32 * TICRATE)?)
        } else {
            None
        };
        let size = (WIDTH as i32, HEIGHT as i32);
        let fullscreen = options.fullscreen;
        Ok(Window {
            sdl,
            picture: Picture::open(sdl, title, size, SHOWN_HEIGHT, ZOOM, fullscreen)?,
            speaker,
            start: Instant::now(),
            clock: Clock::default(),
            late: false,
            mouse: Mouse::default(),
            use_mouse: options.mouse,
            grabbed: false,
            // As in the original, until it is known.
            focused: true,
            visible: true,
            fullscreen,
        })
    }

    /// `UpdateGrab` and `MouseShouldBeGrabbed`
    fn update_grab(&mut self, wanted: bool) {
        let grab = self.use_mouse && self.focused && (self.fullscreen || wanted);
        if grab == self.grabbed {
            return;
        }
        self.grabbed = grab;
        if let Err(e) = self.sdl.grab_mouse(grab) {
            eprintln!("doom-play: {e}");
        }
        // The way to here is not the player's.
        self.sdl.mouse_motion();
    }

    fn waiting(&self) -> Option<f64> {
        let speaker = self.speaker.as_ref()?;
        Some(speaker.waiting() as f64 / NUMBERS_PER_FRAME as f64)
    }

    fn play(&self, samples: &[i16]) -> Result<(), String> {
        let (Some(speaker), Some(waiting)) = (&self.speaker, self.waiting()) else {
            return Ok(());
        };
        if waiting > TOO_MANY {
            return Ok(());
        }
        if waiting == 0.0 {
            speaker.queue(&[0; SILENCE])?;
        }
        speaker.queue(samples)
    }
}

impl Device for Window<'_> {
    fn wait(&mut self) {
        let due = self.clock.frame(self.start.elapsed(), self.waiting());
        self.late = due.late;
        sleep(due.sleep);
        // The desktop gets its answers, also while the screen melts.
        self.sdl.pump();
    }

    /// `I_StartTic`
    fn events(&mut self, game: &mut dyn FnMut(Event), wants_mouse: bool) -> bool {
        self.update_grab(wants_mouse);
        while let Some(event) = self.sdl.event() {
            let mouse = self.use_mouse && self.focused;
            match event {
                SdlEvent::Quit => return false,
                SdlEvent::Key { scancode, modifiers, down: true }
                    if is_fullscreen_key(scancode, modifiers) =>
                {
                    match self.picture.set_fullscreen(!self.fullscreen) {
                        Ok(()) => self.fullscreen = !self.fullscreen,
                        Err(e) => eprintln!("doom-play: {e}"),
                    }
                }
                SdlEvent::Key { scancode, down, .. } => {
                    if let Some(code) = translate(scancode) {
                        game(Event::Key { code, down });
                    }
                }
                SdlEvent::Button { button, down } if mouse => {
                    if let Some(event) = self.mouse.button(button, down) {
                        game(event);
                    }
                }
                SdlEvent::Wheel { y } if mouse => {
                    self.mouse.wheel(y).into_iter().for_each(&mut *game);
                }
                SdlEvent::Button { .. } | SdlEvent::Wheel { .. } => {}
                SdlEvent::Visible(visible) => self.visible = visible,
                SdlEvent::Focus(focused) => self.focused = focused,
            }
        }
        if self.use_mouse && self.focused {
            let (x, y) = self.sdl.mouse_motion();
            if let Some(event) = self.mouse.motion(x, y) {
                game(event);
            }
        }
        true
    }

    /// `I_FinishUpdate`
    fn show(&mut self, show: &Show) -> Result<(), String> {
        self.play(show.samples())?;
        if self.late || !self.visible {
            return Ok(());
        }
        let colors: Vec<u32> = show
            .palette()
            .chunks_exact(3)
            .map(|c| u32::from_be_bytes([0xff, c[0], c[1], c[2]]))
            .collect();
        let pixels: Vec<u32> = show.screen().iter().map(|&p| colors[usize::from(p)]).collect();
        self.picture.show(&pixels)
    }
}
