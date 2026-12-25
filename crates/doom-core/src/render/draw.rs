//! Columns of walls and spans of floors on the screen (`r_draw.c`).

use super::Renderer;
use crate::{
    fixed::{Fixed, FRACBITS},
    video::{Column, HEIGHT, WIDTH},
    wad::Lump,
};

/// What `R_DrawColumn` finds in global variables (`dc_x` and so on).
#[derive(Debug, Clone, Copy)]
pub(super) struct WallColumn<'a> {
    pub x: i32,
    /// The first and the last row.
    pub yl: i32,
    pub yh: i32,
    /// How far a row goes in the texture.
    pub iscale: Fixed,
    /// The place in the texture at the middle of the view.
    pub texturemid: Fixed,
    pub colormap: usize,
    pub source: Column<'a>,
}

/// What `R_DrawSpan` finds in global variables (`ds_y` and so on).
#[derive(Debug, Clone, Copy)]
pub(super) struct Span<'a> {
    pub y: i32,
    pub x1: i32,
    pub x2: i32,
    pub xfrac: Fixed,
    pub yfrac: Fixed,
    pub xstep: Fixed,
    pub ystep: Fixed,
    pub colormap: usize,
    /// 64x64 pixels.
    pub source: Lump<'a>,
}

impl Renderer {
    /// A light table.
    fn colormap(&self, n: usize) -> Result<&[u8], String> {
        self.colormaps
            .get(n * 256..(n + 1) * 256)
            .ok_or_else(|| "there is no such light table".into())
    }

    /// Where a place in the view is on the screen (`ylookup`, `columnofs`).
    fn screen_at(&self, x: i32, y: i32) -> usize {
        let (left, top) = self.size.window;
        (y + top) as usize * WIDTH + ((x << self.size.detailshift) + left) as usize
    }

    /// `R_DrawColumn`, `R_DrawColumnLow`
    pub(super) fn draw_column(&self, screen: &mut [u8], c: &WallColumn) -> Result<(), String> {
        if c.yh < c.yl {
            return Ok(());
        }
        if c.x < 0 || c.x >= self.size.width || c.yl < 0 || c.yh >= HEIGHT as i32 {
            return Err(format!("R_DrawColumn: {} to {} at {}", c.yl, c.yh, c.x));
        }
        let colormap = self.colormap(c.colormap)?;
        let pixels = 1 << self.size.detailshift;
        let from_middle = c.yl - self.size.centery;
        let mut frac = c
            .texturemid
            .wrapping_add(from_middle.wrapping_mul(c.iscale));
        let start = self.screen_at(c.x, c.yl);
        let rows = screen[start..].chunks_mut(WIDTH);
        for row in rows.take((c.yh - c.yl + 1) as usize) {
            let texel = c.source.at(((frac >> FRACBITS) & 127) as isize);
            row[..pixels].fill(colormap[usize::from(texel)]);
            frac = frac.wrapping_add(c.iscale);
        }
        Ok(())
    }

    /// `R_DrawSpan`, `R_DrawSpanLow`. Both coordinates are in one number, 6
    /// bits before and 10 after the point, so the lower carries into the upper.
    pub(super) fn draw_span(&self, screen: &mut [u8], s: &Span) -> Result<(), String> {
        let colormap = self.colormap(s.colormap)?;
        let pack = |x: Fixed, y: Fixed| {
            let (x, y) = ((x << 10) as u32, (y >> 6) as u32);
            (x & 0xffff_0000) | (y & 0xffff)
        };
        let mut position = pack(s.xfrac, s.yfrac);
        let step = pack(s.xstep, s.ystep);
        let pixels = 1 << self.size.detailshift;
        let start = self.screen_at(s.x1, s.y);
        let length = (s.x2 - s.x1 + 1) as usize * pixels;
        for dest in screen[start..start + length].chunks_mut(pixels) {
            let spot = (position >> 26) | ((position >> 4) & 0x0fc0);
            dest.fill(colormap[usize::from(s.source.at(spot as isize))]);
            position = position.wrapping_add(step);
        }
        Ok(())
    }
}
