//! SDL2, loaded when the program starts: `libSDL2` is part of the system, not
//! of this program, and is not needed to build it. This is the only module
//! with `unsafe` code. What it gives to the others is safe.
//!
//! The declarations are those of the SDL 2.0 headers. SDL2 keeps them for all
//! its versions.

use std::{
    env,
    ffi::{c_char, c_int, c_void, CStr, CString},
    marker::PhantomData,
    ptr::{null, null_mut, NonNull},
};

/// The names of the library, the usual one first.
const NAMES: [&CStr; 3] = [c"libSDL2-2.0.so.0", c"libSDL2-2.0.so", c"libSDL2.so"];

const INIT_AUDIO: u32 = 0x10;
const INIT_VIDEO: u32 = 0x20;
const WINDOWPOS_CENTERED: c_int = 0x2fff_0000;
const WINDOW_RESIZABLE: u32 = 0x20;
const WINDOW_FULLSCREEN_DESKTOP: u32 = 0x1001;
const WINDOW_ALLOW_HIGHDPI: u32 = 0x2000;
const RENDERER_SOFTWARE: u32 = 1;
const RENDERER_PRESENTVSYNC: u32 = 4;
const RENDERER_TARGETTEXTURE: u32 = 8;
const PIXELFORMAT_ARGB8888: u32 = 0x1636_2004;
const TEXTUREACCESS_STREAMING: c_int = 1;
const TEXTUREACCESS_TARGET: c_int = 2;
const HINT_SCALE_QUALITY: &CStr = c"SDL_RENDER_SCALE_QUALITY";
/// Signed 16 bit, in this computer's order.
const AUDIO_S16SYS: u16 = if cfg!(target_endian = "big") { 0x9010 } else { 0x8010 };

const EVENT_QUIT: u32 = 0x100;
const EVENT_WINDOW: u32 = 0x200;
const EVENT_KEYDOWN: u32 = 0x300;
const EVENT_KEYUP: u32 = 0x301;
const EVENT_MOUSEBUTTONDOWN: u32 = 0x401;
const EVENT_MOUSEBUTTONUP: u32 = 0x402;
const EVENT_MOUSEWHEEL: u32 = 0x403;
const WINDOW_MINIMIZED: u8 = 7;
const WINDOW_MAXIMIZED: u8 = 8;
const WINDOW_RESTORED: u8 = 9;
const WINDOW_FOCUS_GAINED: u8 = 12;
const WINDOW_FOCUS_LOST: u8 = 13;

/// `SDL_Event`: a union of 56 bytes, here with room to spare.
#[repr(C, align(8))]
struct RawEvent([u8; 128]);

/// `SDL_AudioSpec`
#[repr(C)]
struct AudioSpec {
    freq: c_int,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: *const c_void,
    userdata: *mut c_void,
}

/// `SDL_Window`, `SDL_Renderer` and `SDL_Texture`: only their addresses are
/// known.
enum RawWindow {}
enum RawRenderer {}
enum RawTexture {}

/// The functions of the library that are used here.
macro_rules! functions {
    ($($name:ident: fn($($arg:ty),*) $(-> $result:ty)?;)*) => {
        #[allow(non_snake_case)]
        struct Functions {
            $($name: unsafe extern "C" fn($($arg),*) $(-> $result)?,)*
        }

        impl Functions {
            /// # Safety
            ///
            /// `library` must be an open SDL2.
            unsafe fn load(library: NonNull<c_void>) -> Result<Functions, String> {
                Ok(Functions {
                    $($name: {
                        let name = concat!(stringify!($name), "\0");
                        // SAFETY: the name ends with a zero.
                        let address = unsafe { dlsym(library.as_ptr(), name.as_ptr().cast()) };
                        if address.is_null() {
                            let name = stringify!($name);
                            return Err(format!("this SDL2 is too old: it has no {name}"));
                        }
                        // SAFETY: SDL2 declares the function like this.
                        unsafe {
                            std::mem::transmute::<
                                *mut c_void,
                                unsafe extern "C" fn($($arg),*) $(-> $result)?,
                            >(address)
                        }
                    },)*
                })
            }
        }
    };
}

functions! {
    SDL_Init: fn(u32) -> c_int;
    SDL_Quit: fn();
    SDL_GetError: fn() -> *const c_char;
    SDL_GetCurrentVideoDriver: fn() -> *const c_char;
    SDL_SetHint: fn(*const c_char, *const c_char) -> c_int;
    SDL_CreateWindow: fn(*const c_char, c_int, c_int, c_int, c_int, u32) -> *mut RawWindow;
    SDL_SetWindowMinimumSize: fn(*mut RawWindow, c_int, c_int);
    SDL_SetWindowFullscreen: fn(*mut RawWindow, u32) -> c_int;
    SDL_DestroyWindow: fn(*mut RawWindow);
    SDL_CreateRenderer: fn(*mut RawWindow, c_int, u32) -> *mut RawRenderer;
    SDL_DestroyRenderer: fn(*mut RawRenderer);
    SDL_GetRendererOutputSize: fn(*mut RawRenderer, *mut c_int, *mut c_int) -> c_int;
    SDL_RenderSetLogicalSize: fn(*mut RawRenderer, c_int, c_int) -> c_int;
    SDL_CreateTexture: fn(*mut RawRenderer, u32, c_int, c_int, c_int) -> *mut RawTexture;
    SDL_DestroyTexture: fn(*mut RawTexture);
    SDL_UpdateTexture: fn(*mut RawTexture, *const c_void, *const c_void, c_int) -> c_int;
    SDL_SetRenderTarget: fn(*mut RawRenderer, *mut RawTexture) -> c_int;
    SDL_SetRenderDrawColor: fn(*mut RawRenderer, u8, u8, u8, u8) -> c_int;
    SDL_RenderClear: fn(*mut RawRenderer) -> c_int;
    SDL_RenderCopy: fn(*mut RawRenderer, *mut RawTexture, *const c_void, *const c_void) -> c_int;
    SDL_RenderPresent: fn(*mut RawRenderer);
    SDL_PumpEvents: fn();
    SDL_PollEvent: fn(*mut RawEvent) -> c_int;
    SDL_SetRelativeMouseMode: fn(c_int) -> c_int;
    SDL_GetRelativeMouseState: fn(*mut c_int, *mut c_int) -> u32;
    SDL_OpenAudioDevice: fn(*const c_char, c_int, *const AudioSpec, *mut AudioSpec, c_int) -> u32;
    SDL_PauseAudioDevice: fn(u32, c_int);
    SDL_QueueAudio: fn(u32, *const c_void, u32) -> c_int;
    SDL_GetQueuedAudioSize: fn(u32) -> u32;
    SDL_CloseAudioDevice: fn(u32);
}

#[cfg(unix)]
extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// Other systems can build the program, but have no `dlopen` for the window.
#[cfg(not(unix))]
unsafe fn dlopen(_: *const c_char, _: c_int) -> *mut c_void {
    null_mut()
}
#[cfg(not(unix))]
unsafe fn dlsym(_: *mut c_void, _: *const c_char) -> *mut c_void {
    null_mut()
}

/// Something that happened to the window, the keyboard or the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdlEvent {
    /// The window is to be closed, or the program to end (Ctrl+C).
    Quit,
    Key { scancode: u32, modifiers: u16, down: bool },
    Button { button: u8, down: bool },
    Wheel { y: i32 },
    /// The window can be seen, or not.
    Visible(bool),
    Focus(bool),
}

/// The library, started. There is only one, for one thread. Windows and sound
/// cards cannot outlive it.
pub struct Sdl {
    f: Functions,
    _one_thread: PhantomData<*const ()>,
}

const NO_DISPLAY: &str = "Is there a display (DISPLAY, WAYLAND_DISPLAY)?";

impl Sdl {
    /// Loads the library and connects to the display, and to the sound system
    /// if it is wanted.
    pub fn start(sound: bool) -> Result<Sdl, String> {
        const RTLD_NOW: c_int = 2;
        // SAFETY: the names end with a zero. Loading the library runs its
        // start code, which SDL2 allows at any time.
        let open = |name: &CStr| NonNull::new(unsafe { dlopen(name.as_ptr(), RTLD_NOW) });
        // It is never closed, so its functions stay.
        let library = NAMES.into_iter().find_map(open).ok_or(
            "there is no SDL2 on this computer. Install it: the package is libsdl2-2.0-0 \
             in Debian and Ubuntu, SDL2 in Fedora, sdl2 in Arch Linux and others",
        )?;
        // SAFETY: these are names of SDL2.
        let f = unsafe { Functions::load(library) }?;
        let sdl = Sdl { f, _one_thread: PhantomData };
        // SAFETY: always allowed. If it fails, `Drop` cleans up.
        if unsafe { (sdl.f.SDL_Init)(INIT_VIDEO) } != 0 {
            return Err(format!("cannot open a window: {}. {NO_DISPLAY}", sdl.error()));
        }
        // SAFETY: always allowed; it returns nothing or a constant text.
        let driver = unsafe { (sdl.f.SDL_GetCurrentVideoDriver)() };
        // Without a display SDL2 can take one that nobody sees.
        let unseen = [c"offscreen", c"dummy"];
        // SAFETY: it is no null pointer, and ends with a zero.
        let is_unseen = !driver.is_null() && unseen.contains(&unsafe { CStr::from_ptr(driver) });
        if is_unseen && env::var_os("SDL_VIDEODRIVER").is_none() {
            return Err(format!("cannot open a window. {NO_DISPLAY}"));
        }
        // SAFETY: always allowed.
        if sound && unsafe { (sdl.f.SDL_Init)(INIT_AUDIO) } != 0 {
            return Err(sdl.no_sound());
        }
        Ok(sdl)
    }

    fn error(&self) -> String {
        // SAFETY: SDL_GetError always returns a text that ends with a zero. It
        // is copied before the next call.
        let text = unsafe { CStr::from_ptr((self.f.SDL_GetError)()) };
        text.to_string_lossy().into_owned()
    }

    fn no_sound(&self) -> String {
        format!("cannot open the sound card: {}. --no-sound plays without", self.error())
    }

    fn check(&self, what: &str, result: c_int) -> Result<(), String> {
        if result < 0 {
            return Err(format!("{what} failed: {}", self.error()));
        }
        Ok(())
    }

    /// The next event that this program knows, if there is one.
    pub fn event(&self) -> Option<SdlEvent> {
        let mut raw = RawEvent([0; 128]);
        // SAFETY: there is room for any event. SDL is started.
        while unsafe { (self.f.SDL_PollEvent)(&mut raw) } != 0 {
            let event = raw.known();
            if event.is_some() {
                return event;
            }
        }
        None
    }

    /// Lets SDL talk to the desktop. The events stay for later.
    pub fn pump(&self) {
        // SAFETY: SDL is started, and this is the thread that did it.
        unsafe { (self.f.SDL_PumpEvents)() }
    }

    /// Hides the pointer and keeps it in the window, or gives it back.
    pub fn grab_mouse(&self, on: bool) -> Result<(), String> {
        // SAFETY: SDL is started.
        self.check("taking the mouse", unsafe { (self.f.SDL_SetRelativeMouseMode)(on.into()) })
    }

    /// How far the mouse went since the last call.
    pub fn mouse_motion(&self) -> (i32, i32) {
        let (mut x, mut y) = (0, 0);
        // SAFETY: both addresses are good for one number.
        unsafe { (self.f.SDL_GetRelativeMouseState)(&mut x, &mut y) };
        (x, y)
    }
}

impl Drop for Sdl {
    fn drop(&mut self) {
        // SAFETY: windows and sound cards borrow `self`, so they are gone.
        unsafe { (self.f.SDL_Quit)() }
    }
}

impl RawEvent {
    fn int(&self, at: usize) -> u32 {
        let b = &self.0;
        u32::from_ne_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
    }

    /// The numbers are the places of the fields in `SDL_KeyboardEvent`,
    /// `SDL_MouseButtonEvent`, `SDL_MouseWheelEvent` and `SDL_WindowEvent`.
    fn known(&self) -> Option<SdlEvent> {
        Some(match self.int(0) {
            EVENT_QUIT => SdlEvent::Quit,
            kind @ (EVENT_KEYDOWN | EVENT_KEYUP) => SdlEvent::Key {
                scancode: self.int(16),
                modifiers: u16::from_ne_bytes([self.0[24], self.0[25]]),
                down: kind == EVENT_KEYDOWN,
            },
            kind @ (EVENT_MOUSEBUTTONDOWN | EVENT_MOUSEBUTTONUP) => {
                SdlEvent::Button { button: self.0[16], down: kind == EVENT_MOUSEBUTTONDOWN }
            }
            EVENT_MOUSEWHEEL => SdlEvent::Wheel { y: self.int(20) as i32 },
            EVENT_WINDOW => match self.0[12] {
                WINDOW_MINIMIZED => SdlEvent::Visible(false),
                WINDOW_MAXIMIZED | WINDOW_RESTORED => SdlEvent::Visible(true),
                WINDOW_FOCUS_GAINED => SdlEvent::Focus(true),
                WINDOW_FOCUS_LOST => SdlEvent::Focus(false),
                _ => return None,
            },
            _ => return None,
        })
    }
}

/// A window that shows one picture of a fixed size, as large as it can.
pub struct Picture<'a> {
    sdl: &'a Sdl,
    window: *mut RawWindow,
    renderer: *mut RawRenderer,
    /// The picture.
    small: *mut RawTexture,
    /// The picture with every pixel as a block, and how many times larger it
    /// is. It is drawn to the window from here.
    large: *mut RawTexture,
    scale: (c_int, c_int),
    width: c_int,
    height: c_int,
    /// The height that the picture is stretched to.
    shown_height: c_int,
}

impl<'a> Picture<'a> {
    /// The picture has `width` times `height` pixels. It is shown as if it had
    /// `shown_height` rows, `zoom` times larger.
    pub fn open(
        sdl: &'a Sdl,
        title: &str,
        (width, height): (i32, i32),
        shown_height: i32,
        zoom: i32,
        fullscreen: bool,
    ) -> Result<Picture<'a>, String> {
        let title = CString::new(title).map_err(|e| e.to_string())?;
        let mut flags = WINDOW_RESIZABLE | WINDOW_ALLOW_HIGHDPI;
        if fullscreen {
            flags |= WINDOW_FULLSCREEN_DESKTOP;
        }
        let mut picture = Picture {
            sdl,
            window: null_mut(),
            renderer: null_mut(),
            small: null_mut(),
            large: null_mut(),
            scale: (0, 0),
            width,
            height,
            shown_height,
        };
        let f = &sdl.f;
        let fail = |what: &str| Err(format!("cannot open {what}: {}", sdl.error()));
        // SAFETY: SDL is started, and the title ends with a zero. Each address
        // is checked before it is used. If something fails, `Drop` cleans up.
        unsafe {
            let center = WINDOWPOS_CENTERED;
            let (w, h) = (width * zoom, shown_height * zoom);
            picture.window = (f.SDL_CreateWindow)(title.as_ptr(), center, center, w, h, flags);
            if picture.window.is_null() {
                return fail("a window");
            }
            (f.SDL_SetWindowMinimumSize)(picture.window, width, shown_height);

            // Like the original, with the graphics card or else without.
            let first = RENDERER_TARGETTEXTURE | RENDERER_PRESENTVSYNC;
            let second = RENDERER_TARGETTEXTURE | RENDERER_SOFTWARE;
            for flags in [first, second] {
                if picture.renderer.is_null() {
                    picture.renderer = (f.SDL_CreateRenderer)(picture.window, -1, flags);
                }
            }
            if picture.renderer.is_null() {
                return fail("a renderer");
            }
            let shape = (f.SDL_RenderSetLogicalSize)(picture.renderer, width, shown_height);
            sdl.check("setting the shape of the picture", shape)?;
            let black = (f.SDL_SetRenderDrawColor)(picture.renderer, 0, 0, 0, 255);
            sdl.check("setting the colour of the edges", black)?;
        }
        picture.small = picture.texture(c"nearest", TEXTUREACCESS_STREAMING, width, height)?;
        Ok(picture)
    }

    fn texture(
        &self,
        quality: &CStr,
        access: c_int,
        width: c_int,
        height: c_int,
    ) -> Result<*mut RawTexture, String> {
        let f = &self.sdl.f;
        // SAFETY: both texts end with a zero, and the renderer is there.
        let texture = unsafe {
            (f.SDL_SetHint)(HINT_SCALE_QUALITY.as_ptr(), quality.as_ptr());
            (f.SDL_CreateTexture)(self.renderer, PIXELFORMAT_ARGB8888, access, width, height)
        };
        if texture.is_null() {
            let error = self.sdl.error();
            return Err(format!("cannot create a picture of {width}x{height}: {error}"));
        }
        Ok(texture)
    }

    /// Makes `large` fit the window: `CreateUpscaledTexture`.
    fn fit(&mut self) -> Result<(), String> {
        let f = &self.sdl.f;
        let (mut w, mut h) = (0, 0);
        // SAFETY: the renderer is there, and both addresses are good.
        let result = unsafe { (f.SDL_GetRendererOutputSize)(self.renderer, &mut w, &mut h) };
        self.sdl.check("asking for the size of the window", result)?;
        let scale = upscale((w, h), (self.width, self.height), self.shown_height);
        if scale == self.scale {
            return Ok(());
        }
        let (width, height) = (self.width * scale.0, self.height * scale.1);
        let large = self.texture(c"linear", TEXTUREACCESS_TARGET, width, height)?;
        if !self.large.is_null() {
            // SAFETY: nothing else has its address.
            unsafe { (f.SDL_DestroyTexture)(self.large) };
        }
        (self.large, self.scale) = (large, scale);
        Ok(())
    }

    /// Shows the pixels: alpha, red, green and blue, from the highest bits
    /// down. This can wait for the display.
    pub fn show(&mut self, pixels: &[u32]) -> Result<(), String> {
        assert_eq!(pixels.len(), (self.width * self.height) as usize);
        self.fit()?;
        let (f, renderer) = (&self.sdl.f, self.renderer);
        // SAFETY: the renderer and both textures are there and belong
        // together, and there are as many pixels as the small one has.
        unsafe {
            let pitch = self.width * 4;
            let new = (f.SDL_UpdateTexture)(self.small, null(), pixels.as_ptr().cast(), pitch);
            self.sdl.check("changing the picture", new)?;
            self.sdl.check("clearing the window", (f.SDL_RenderClear)(renderer))?;
            self.sdl.check("drawing", (f.SDL_SetRenderTarget)(renderer, self.large))?;
            self.sdl.check("drawing", (f.SDL_RenderCopy)(renderer, self.small, null(), null()))?;
            self.sdl.check("drawing", (f.SDL_SetRenderTarget)(renderer, null_mut()))?;
            self.sdl.check("drawing", (f.SDL_RenderCopy)(renderer, self.large, null(), null()))?;
            (f.SDL_RenderPresent)(renderer);
        }
        Ok(())
    }

    pub fn set_fullscreen(&self, on: bool) -> Result<(), String> {
        let flags = if on { WINDOW_FULLSCREEN_DESKTOP } else { 0 };
        // SAFETY: the window is there.
        let result = unsafe { (self.sdl.f.SDL_SetWindowFullscreen)(self.window, flags) };
        self.sdl.check("changing to or from full screen", result)
    }
}

impl Drop for Picture<'_> {
    fn drop(&mut self) {
        let f = &self.sdl.f;
        // SAFETY: each is there or null, and is destroyed once.
        unsafe {
            for texture in [self.small, self.large] {
                if !texture.is_null() {
                    (f.SDL_DestroyTexture)(texture);
                }
            }
            if !self.renderer.is_null() {
                (f.SDL_DestroyRenderer)(self.renderer);
            }
            if !self.window.is_null() {
                (f.SDL_DestroyWindow)(self.window);
            }
        }
    }
}

/// How many times larger each pixel must be in a window of this size, across
/// and down: the next whole numbers, but no more than 16 million pixels.
fn upscale(window: (i32, i32), (width, height): (i32, i32), shown_height: i32) -> (i32, i32) {
    let (mut w, mut h) = (window.0.max(1), window.1.max(1));
    if i64::from(w) * i64::from(shown_height) < i64::from(h) * i64::from(width) {
        h = (i64::from(w) * i64::from(shown_height) / i64::from(width)) as i32;
    } else {
        w = (i64::from(h) * i64::from(width) / i64::from(shown_height)) as i32;
    }
    let up = |size: i32, of: i32| (size.max(1) + of - 1) / of;
    let (mut across, mut down) = (up(w, width), up(h, height));
    while i64::from(across * down) * i64::from(width * height) > 16_000_000 {
        if across > down {
            across -= 1;
        } else {
            down -= 1;
        }
    }
    (across, down)
}

/// An open sound card. It plays the samples that wait in a queue.
pub struct Speaker<'a> {
    sdl: &'a Sdl,
    device: u32,
}

impl<'a> Speaker<'a> {
    /// `rate` stereo samples of 16 bits a second.
    pub fn open(sdl: &'a Sdl, rate: i32) -> Result<Speaker<'a>, String> {
        let spec = |samples| AudioSpec {
            freq: rate,
            format: AUDIO_S16SYS,
            channels: 2,
            silence: 0,
            samples,
            padding: 0,
            size: 0,
            callback: null(),
            userdata: null_mut(),
        };
        let (want, mut have) = (spec(1024), spec(0));
        // SAFETY: both are complete. No name stands for the usual card, and
        // without a callback SDL plays the queue. It converts what the card
        // cannot do itself.
        let device = unsafe { (sdl.f.SDL_OpenAudioDevice)(null(), 0, &want, &mut have, 0) };
        if device == 0 {
            return Err(sdl.no_sound());
        }
        // SAFETY: the device is open.
        unsafe { (sdl.f.SDL_PauseAudioDevice)(device, 0) };
        Ok(Speaker { sdl, device })
    }

    /// Plays these after what waits already.
    pub fn queue(&self, samples: &[i16]) -> Result<(), String> {
        let size = size_of_val(samples) as u32;
        let f = &self.sdl.f;
        // SAFETY: the device is open, and the samples have this size. They are
        // copied.
        let result = unsafe { (f.SDL_QueueAudio)(self.device, samples.as_ptr().cast(), size) };
        self.sdl.check("playing sound", result)
    }

    /// How many numbers wait: two for each stereo sample.
    pub fn waiting(&self) -> usize {
        // SAFETY: the device is open.
        let bytes = unsafe { (self.sdl.f.SDL_GetQueuedAudioSize)(self.device) };
        bytes as usize / size_of::<i16>()
    }
}

impl Drop for Speaker<'_> {
    fn drop(&mut self) {
        // SAFETY: the device is open, and is closed once.
        unsafe { (self.sdl.f.SDL_CloseAudioDevice)(self.device) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_read_from_their_places() {
        let raw = |parts: &[(usize, &[u8])]| {
            let mut event = RawEvent([0; 128]);
            for (at, bytes) in parts {
                event.0[*at..at + bytes.len()].copy_from_slice(bytes);
            }
            event.known()
        };
        let int = |n: u32| n.to_ne_bytes();
        let key = raw(&[(0, &int(0x300)), (16, &int(82)), (24, &0x100u16.to_ne_bytes())]);
        assert_eq!(key, Some(SdlEvent::Key { scancode: 82, modifiers: 0x100, down: true }));
        let button = raw(&[(0, &int(0x402)), (16, &[3])]);
        assert_eq!(button, Some(SdlEvent::Button { button: 3, down: false }));
        let wheel = raw(&[(0, &int(0x403)), (20, &(-1i32).to_ne_bytes())]);
        assert_eq!(wheel, Some(SdlEvent::Wheel { y: -1 }));
        assert_eq!(raw(&[(0, &int(0x200)), (12, &[13])]), Some(SdlEvent::Focus(false)));
        assert_eq!(raw(&[(0, &int(0x100))]), Some(SdlEvent::Quit));
        assert_eq!(raw(&[(0, &int(0x400))]), None);
    }

    #[test]
    fn pixels_become_blocks_that_fill_the_window() {
        let scale = |w, h| upscale((w, h), (320, 200), 240);
        assert_eq!(scale(960, 720), (3, 4));
        // Black at the sides, or above and below.
        assert_eq!(scale(1920, 1080), (5, 6));
        assert_eq!(scale(320, 1000), (1, 2));
        assert_eq!(scale(0, 0), (1, 1));
        let (across, down) = scale(7680, 4320);
        assert!(across * down * 64000 <= 16_000_000 && (across - down).abs() <= 1);
    }

    #[test]
    fn the_structures_have_the_sizes_of_the_headers() {
        assert_eq!(size_of::<AudioSpec>(), 16 + 2 * size_of::<usize>());
        assert_eq!(align_of::<RawEvent>(), 8);
    }
}
