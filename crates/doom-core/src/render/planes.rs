//! Floors, ceilings and the sky (`r_plane.c`, `r_sky.c`). Walls leave the
//! areas above and below them to visplanes, which are drawn after all walls.

use super::{
    draw::{Span, WallColumn},
    Renderer, LIGHTZSHIFT, MAXLIGHTZ,
};
use crate::{
    fixed::{self, Fixed, FRACUNIT},
    game::Game,
    tables::{finecosine, ANG90, ANGLETOFINESHIFT, FINESINE},
    video::{HEIGHT, WIDTH},
    wad::Lump,
};

const MAXVISPLANES: usize = 128;

/// `MAXOPENINGS`
const MAXOPENINGS: usize = WIDTH * 64;

/// From an angle to a column of the sky, which has 1024 around the player.
const ANGLETOSKYSHIFT: u32 = 22;
const SKYTEXTUREMID: Fixed = HEIGHT as i32 / 2 * FRACUNIT;

/// A column without a part of the plane.
const NO_TOP: u8 = 0xff;

/// `visplane_t`: an area of the view with one floor or ceiling. In each
/// column it is one run of rows.
#[derive(Debug, Clone)]
pub(super) struct Visplane {
    height: Fixed,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    /// The first and last row of each column. Column `x` is at `x + 1`, as
    /// there is one more on both sides.
    top: [u8; WIDTH + 2],
    bottom: [u8; WIDTH + 2],
}

impl Visplane {
    /// Takes the rows `top` to `bottom` of a column.
    pub fn mark(&mut self, x: i32, top: i32, bottom: i32) {
        let i = (x + 1) as usize;
        self.top[i] = top as u8;
        self.bottom[i] = bottom as u8;
    }

    fn column(&self, x: i32) -> (i32, i32) {
        let i = (x + 1) as usize;
        (self.top[i].into(), self.bottom[i].into())
    }
}

/// The visplanes of a frame, and what the rows of the last ones left.
#[derive(Debug, Clone)]
pub(super) struct Planes {
    pub list: Vec<Visplane>,
    /// Where the span that is open in a row starts.
    spanstart: [i32; HEIGHT],
    /// For each row, the plane height that the values beside it are for.
    cachedheight: [Fixed; HEIGHT],
    cacheddistance: [Fixed; HEIGHT],
    cachedxstep: [Fixed; HEIGHT],
    cachedystep: [Fixed; HEIGHT],
    basexscale: Fixed,
    baseyscale: Fixed,
}

/// What the spans of one plane have in common.
struct Flat<'a> {
    source: Lump<'a>,
    /// `planeheight`: above or below the eye.
    height: Fixed,
    /// The row of `zlight`.
    light: usize,
}

impl Planes {
    pub fn new() -> Planes {
        Planes {
            list: Vec::new(),
            spanstart: [0; HEIGHT],
            cachedheight: [0; HEIGHT],
            cacheddistance: [0; HEIGHT],
            cachedxstep: [0; HEIGHT],
            cachedystep: [0; HEIGHT],
            basexscale: 0,
            baseyscale: 0,
        }
    }

    /// `R_FindPlane`: the first visplane like this, or a new one.
    pub fn find(
        &mut self,
        height: Fixed,
        picnum: i32,
        lightlevel: i32,
        sky: i32,
    ) -> Result<usize, String> {
        // All of the sky is one plane.
        let (height, lightlevel) = if picnum == sky {
            (0, 0)
        } else {
            (height, lightlevel)
        };
        let same = |p: &Visplane| {
            p.height == height && p.picnum == picnum && p.lightlevel == lightlevel
        };
        match self.list.iter().position(same) {
            Some(n) => Ok(n),
            None => self.add((height, picnum, lightlevel), WIDTH as i32, -1),
        }
    }

    /// `R_CheckPlane`: the visplane to mark the columns `start` to `stop` in.
    /// It is a new one if some of them are taken in this one.
    pub fn check(&mut self, plane: usize, start: i32, stop: i32) -> Result<usize, String> {
        let p = &mut self.list[plane];
        let shared = start.max(p.minx)..=stop.min(p.maxx);
        if shared.into_iter().all(|x| p.column(x).0 == NO_TOP.into()) {
            p.minx = p.minx.min(start);
            p.maxx = p.maxx.max(stop);
            return Ok(plane);
        }
        let kind = (p.height, p.picnum, p.lightlevel);
        self.add(kind, start, stop)
    }

    fn add(
        &mut self,
        (height, picnum, lightlevel): (Fixed, i32, i32),
        minx: i32,
        maxx: i32,
    ) -> Result<usize, String> {
        if self.list.len() == MAXVISPLANES {
            return Err("R_FindPlane: no more visplanes".into());
        }
        self.list.push(Visplane {
            height,
            picnum,
            lightlevel,
            minx,
            maxx,
            top: [NO_TOP; WIDTH + 2],
            bottom: [0; WIDTH + 2],
        });
        Ok(self.list.len() - 1)
    }
}

impl Renderer {
    /// `R_ClearPlanes`
    pub(super) fn clear_planes(&mut self) {
        self.floorclip.fill(self.size.height as i16);
        self.ceilingclip.fill(-1);
        self.lastopening = 0;
        self.planes.list.clear();
        self.planes.cachedheight.fill(0);
        let angle = (self.eye.angle.wrapping_sub(ANG90) >> ANGLETOFINESHIFT) as usize;
        let center = self.size.centerxfrac;
        self.planes.basexscale = fixed::div(finecosine(angle), center);
        self.planes.baseyscale = fixed::div(FINESINE[angle], center).wrapping_neg();
    }

    /// `R_DrawPlanes`
    pub(super) fn draw_planes(&mut self, game: &Game, screen: &mut [u8]) -> Result<(), String> {
        if self.lastopening > MAXOPENINGS {
            return Err("R_DrawPlanes: opening overflow".into());
        }
        for n in 0..self.planes.list.len() {
            let p = &mut self.planes.list[n];
            let (minx, maxx) = (p.minx, p.maxx);
            if minx > maxx {
                continue;
            }
            if p.picnum == game.sky_flat {
                self.draw_sky(game, screen, n)?;
                continue;
            }
            // The translation table ends in zeros (docs/FORMAT.md).
            let flat = usize::try_from(p.picnum)
                .ok()
                .and_then(|n| game.flat_translation.get(n))
                .map_or(0, |&f| f as usize);
            let (height, light) = (p.height, p.lightlevel);
            p.mark(maxx + 1, NO_TOP.into(), 0);
            p.mark(minx - 1, NO_TOP.into(), 0);
            let flat = Flat {
                source: game.wad.lump(game.flats.first + flat)?,
                height: height.wrapping_sub(self.eye.z).wrapping_abs(),
                light: self.light_row(light, 0),
            };
            for x in minx..=maxx + 1 {
                let p = &self.planes.list[n];
                let (before, now) = (p.column(x - 1), p.column(x));
                self.make_spans(screen, &flat, x, before, now)?;
            }
        }
        Ok(())
    }

    /// The sky is a wall texture around the player, always at full light.
    fn draw_sky(&self, game: &Game, screen: &mut [u8], plane: usize) -> Result<(), String> {
        let p = &self.planes.list[plane];
        for x in p.minx..=p.maxx {
            let (yl, yh) = p.column(x);
            if yl > yh {
                continue;
            }
            let angle = self.eye.angle.wrapping_add(self.size.xtoviewangle[x as usize]);
            let column = (angle >> ANGLETOSKYSHIFT) as i32;
            let c = WallColumn {
                x,
                yl,
                yh,
                iscale: self.size.pspriteiscale >> self.size.detailshift,
                texturemid: SKYTEXTUREMID,
                colormap: 0,
                source: game.textures.column(&game.wad, game.sky_texture, column)?,
            };
            self.draw_column(screen, &c)?;
        }
        Ok(())
    }

    /// `R_MakeSpans`: draws the spans that end before column `x` and starts
    /// those that begin in it, from the rows of both columns.
    fn make_spans(
        &mut self,
        screen: &mut [u8],
        flat: &Flat,
        x: i32,
        (mut t1, mut b1): (i32, i32),
        (mut t2, mut b2): (i32, i32),
    ) -> Result<(), String> {
        while t1 < t2 && t1 <= b1 {
            self.map_plane(screen, flat, t1, x - 1)?;
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            self.map_plane(screen, flat, b1, x - 1)?;
            b1 -= 1;
        }
        while t2 < t1 && t2 <= b2 {
            self.planes.spanstart[t2 as usize] = x;
            t2 += 1;
        }
        while b2 > b1 && b2 >= t2 {
            self.planes.spanstart[b2 as usize] = x;
            b2 -= 1;
        }
        Ok(())
    }

    /// `R_MapPlane`: draws the span in row `y` that ends in column `x2`.
    fn map_plane(
        &mut self,
        screen: &mut [u8],
        flat: &Flat,
        y: i32,
        x2: i32,
    ) -> Result<(), String> {
        let (size, planes) = (&self.size, &mut self.planes);
        let row = y as usize;
        let x1 = planes.spanstart[row];
        if x2 < x1 || x1 < 0 || x2 >= size.width || y >= size.height {
            return Err(format!("R_MapPlane: {x1}, {x2} at {y}"));
        }
        if planes.cachedheight[row] != flat.height {
            planes.cachedheight[row] = flat.height;
            let distance = fixed::mul(flat.height, size.yslope[row]);
            planes.cacheddistance[row] = distance;
            planes.cachedxstep[row] = fixed::mul(distance, planes.basexscale);
            planes.cachedystep[row] = fixed::mul(distance, planes.baseyscale);
        }
        let distance = planes.cacheddistance[row];
        let (xstep, ystep) = (planes.cachedxstep[row], planes.cachedystep[row]);

        let length = fixed::mul(distance, size.distscale[x1 as usize]);
        let angle = self.eye.angle.wrapping_add(size.xtoviewangle[x1 as usize]);
        let angle = (angle >> ANGLETOFINESHIFT) as usize;
        let xfrac = self.eye.x.wrapping_add(fixed::mul(finecosine(angle), length));
        let yfrac = self
            .eye
            .y
            .wrapping_neg()
            .wrapping_sub(fixed::mul(FINESINE[angle], length));
        // A negative distance counts as a long one.
        let z = ((distance >> LIGHTZSHIFT) as u32 as usize).min(MAXLIGHTZ - 1);
        let colormap = self
            .eye
            .fixedcolormap
            .unwrap_or_else(|| self.zlight[flat.light][z].into());
        let span = Span {
            y,
            x1,
            x2,
            xfrac,
            yfrac,
            xstep,
            ystep,
            colormap,
            source: flat.source,
        };
        self.draw_span(screen, &span)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planes_are_shared_until_a_column_is_taken_twice() {
        let mut p = Planes::new();
        let sky = 9;
        assert_eq!(p.find(5, 1, 100, sky), Ok(0));
        assert_eq!(p.find(5, 1, 100, sky), Ok(0));
        assert_eq!(p.find(5, 1, 101, sky), Ok(1));
        // The sky is the same at every height and light.
        assert_eq!((p.find(5, sky, 1, sky), p.find(6, sky, 2, sky)), (Ok(2), Ok(2)));

        assert_eq!(p.check(0, 10, 20), Ok(0));
        p.list[0].mark(15, 3, 4);
        assert_eq!(p.check(0, 16, 30), Ok(0));
        assert_eq!((p.list[0].minx, p.list[0].maxx), (10, 30));
        assert_eq!(p.check(0, 5, 15), Ok(3));
        assert_eq!((p.list[3].minx, p.list[3].maxx), (5, 15));
    }

    #[test]
    fn the_129th_plane_is_fatal() {
        let mut p = Planes::new();
        assert!((0..128).all(|h| p.find(h, 1, 0, 9).is_ok()));
        assert!(p.find(128, 1, 0, 9).is_err());
        assert_eq!(p.find(7, 1, 0, 9), Ok(7));
    }
}
