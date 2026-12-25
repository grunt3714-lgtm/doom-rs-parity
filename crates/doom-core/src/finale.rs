//! The story after some levels, and the pictures after it (`f_finale.c`). The
//! cast of monsters is not ported yet.

use crate::{
    game::{Game, GameMode},
    intermission::{FinaleStage, TEXTSPEED},
    messages::Font,
    sound::SoundOrigin,
    sounds::SFX_PISTOL,
    stop::Stop,
    strings::*,
    video::{self, Patch, HEIGHT, WIDTH},
};

/// `textscreens`: the pattern behind a story, and its text. The original keeps
/// the last one if there is none for the level.
pub(crate) fn story(game: &Game) -> Option<(&'static str, &'static str)> {
    Some(match (game.mode, game.episode, game.map) {
        (GameMode::Commercial, _, 6) => ("SLIME16", C1TEXT),
        (GameMode::Commercial, _, 11) => ("RROCK14", C2TEXT),
        (GameMode::Commercial, _, 20) => ("RROCK07", C3TEXT),
        (GameMode::Commercial, _, 30) => ("RROCK17", C4TEXT),
        (GameMode::Commercial, _, 15) => ("RROCK13", C5TEXT),
        (GameMode::Commercial, _, 31) => ("RROCK19", C6TEXT),
        (GameMode::Commercial, ..) => return None,
        (_, 1, 8) => ("FLOOR4_8", E1TEXT),
        (_, 2, 8) => ("SFLR6_1", E2TEXT),
        (_, 3, 8) => ("MFLR8_4", E3TEXT),
        (_, 4, 8) => ("MFLR8_3", E4TEXT),
        _ => return None,
    })
}

/// What `draw` cannot draw yet, if that is what comes now.
pub(crate) fn unported(game: &Game) -> Option<&'static str> {
    match game.finale_stage {
        FinaleStage::Text if story(game).is_some() => None,
        FinaleStage::Text => Some("a story after this level"),
        FinaleStage::ArtScreen => None,
        FinaleStage::Cast => Some("F_CastDrawer"),
    }
}

/// `F_Drawer`
pub(crate) fn draw(game: &mut Game, font: &Font, screen: &mut [u8]) -> Result<(), Stop> {
    if let Some(what) = unported(game) {
        return Stop::unported(what);
    }
    if game.finale_stage == FinaleStage::ArtScreen {
        return Ok(draw_art(game, screen)?);
    }
    let Some((flat, text)) = story(game) else {
        return Ok(());
    };
    let strings = &game.defs.strings;
    let flat = game.wad.lump_by_name(strings.get(flat))?;
    for (i, pixel) in screen.iter_mut().enumerate() {
        *pixel = flat.at((((i / WIDTH) & 63) * 64 + (i % WIDTH & 63)) as isize);
    }

    let (mut x, mut y) = (10, 10);
    let letters = ((game.finalecount - 10) / TEXTSPEED).max(0) as usize;
    for letter in strings.get(text).bytes().take(letters) {
        if letter == b'\n' {
            x = 10;
            y += 11;
            continue;
        }
        let Some(patch) = font.glyph(&game.wad, letter)? else {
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

/// `F_ArtScreenDrawer`
fn draw_art(game: &mut Game, screen: &mut [u8]) -> Result<(), String> {
    let name = match game.episode {
        1 if game.mode == GameMode::Retail => "CREDIT",
        1 => "HELP2",
        2 => "VICTORY2",
        3 => return scroll_bunny(game, screen),
        4 => "ENDPIC",
        _ => return Ok(()),
    };
    draw_centered(game, screen, name, (WIDTH as i32, HEIGHT as i32))
}

/// Draws a picture as if it had this size and were in the middle.
fn draw_centered(
    game: &Game,
    screen: &mut [u8],
    name: &str,
    (width, height): (i32, i32),
) -> Result<(), String> {
    let patch = Patch::new(game.wad.lump_by_name(game.defs.strings.get(name))?);
    let (x, y) = ((WIDTH as i32 - width) / 2, (HEIGHT as i32 - height) / 2);
    video::draw_patch(screen, x, y, patch)
}

/// `F_BunnyScroll`: one picture moves out to the right and another one comes
/// in from the left. Then shots write "The End".
fn scroll_bunny(game: &mut Game, screen: &mut [u8]) -> Result<(), String> {
    let count = game.finalecount;
    let scrolled = (WIDTH as i32 - (count - 230) / 2).clamp(0, WIDTH as i32) as usize;
    let picture = |name| game.wad.lump_by_name(game.defs.strings.get(name)).map(Patch::new);
    let (last, first) = (picture("PFUB1")?, picture("PFUB2")?);
    for x in 0..WIDTH {
        let (patch, col) = match x + scrolled {
            col @ ..WIDTH => (first, col),
            col => (last, col - WIDTH),
        };
        // `F_DrawPatchCol`
        for post in patch.column(col).posts() {
            for i in 0..post.length {
                if let Some(pixel) = screen.get_mut((post.top + i) as usize * WIDTH + x) {
                    *pixel = post.pixels.at(i as isize);
                }
            }
        }
    }

    let stage = match count {
        ..1130 => return Ok(()),
        ..1180 => {
            game.finale_end = 0;
            0
        }
        _ => ((count - 1180) / 5).min(6),
    };
    if stage > game.finale_end {
        game.start_sound(SoundOrigin::Nowhere, SFX_PISTOL);
        game.finale_end = stage;
    }
    draw_centered(game, screen, &format!("END{stage}"), (13 * 8, 8 * 8))
}
