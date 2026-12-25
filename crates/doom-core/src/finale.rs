//! The story after some levels (`F_TextWrite` in `f_finale.c`). The pictures
//! after it are not ported yet, but the cast of monsters is, in `cast`.

use crate::{
    cast,
    game::{Game, GameMode},
    intermission::{FinaleStage, TEXTSPEED},
    messages::Font,
    render::Renderer,
    stop::Stop,
    strings::*,
    video::{self, WIDTH},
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
        FinaleStage::ArtScreen => Some("F_ArtScreenDrawer"),
        FinaleStage::Cast => None,
    }
}

/// `F_Drawer`
pub(crate) fn draw(
    game: &Game,
    font: &Font,
    renderer: &Renderer,
    screen: &mut [u8],
) -> Result<(), Stop> {
    if game.finale_stage == FinaleStage::Cast {
        return Ok(cast::draw(game, font, renderer, screen)?);
    }
    if let Some(what) = unported(game) {
        return Stop::unported(what);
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
