//! Walls (`r_segs.c`), and textures with holes in the middle of two-sided
//! lines, which are drawn together with the things (`R_DrawMaskedColumn` in
//! `r_things.c`).

use super::{
    beyond::AFTER_FINETANGENT,
    draw::{Paint, WallColumn},
    Renderer, Room, LIGHTSCALESHIFT, MAXLIGHTSCALE,
};
use crate::{
    fixed::{self, Fixed, FRACBITS, FRACUNIT},
    game::Game,
    level::{ML_DONTPEGBOTTOM, ML_DONTPEGTOP, ML_MAPPED},
    tables::{Angle, ANG180, ANG90, ANGLETOFINESHIFT, FINESINE, FINETANGENT},
    video::Column,
};

/// Walls after this many in a frame are not drawn.
const MAXDRAWSEGS: usize = 256;

// Edges are computed with 12 bits after the point.
const HEIGHTBITS: u32 = 12;
const HEIGHTUNIT: Fixed = 1 << HEIGHTBITS;

/// Which part of a wall hides things behind it.
pub const SIL_BOTTOM: u8 = 1;
pub const SIL_TOP: u8 = 2;

/// Marks a column of a masked texture that has been drawn (`SHRT_MAX`).
const DRAWN: i16 = i16::MAX;

/// The rows that limit what is drawn behind a wall, one for each column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clip {
    /// `negonearray`: -1 everywhere.
    NegOne,
    /// `screenheightarray`: the height of the view everywhere.
    ViewHeight,
    /// Column `x` is at this place plus `x` in the openings.
    Openings(isize),
}

/// `drawseg_t`: a wall that has been drawn.
#[derive(Debug, Clone)]
pub struct DrawSeg {
    /// `curline`
    pub seg: usize,
    /// The first and last column, and the scale there.
    pub x1: i32,
    pub x2: i32,
    pub scale1: Fixed,
    pub scale2: Fixed,
    pub scalestep: Fixed,
    /// `SIL_` bits.
    pub silhouette: u8,
    /// Things above this height are not clipped at the bottom.
    pub bsilheight: Fixed,
    /// Things below this height are not clipped at the top.
    pub tsilheight: Fixed,
    pub sprtopclip: Option<Clip>,
    pub sprbottomclip: Option<Clip>,
    /// Texture columns of a middle texture with holes: column `x` is at this
    /// place plus `x` in the openings.
    pub maskedtexturecol: Option<isize>,
}

/// The seg that is being added, as `R_AddLine` knows it.
#[derive(Debug, Clone, Copy)]
pub(super) struct WallLine {
    pub seg: usize,
    /// `rw_angle1`: the direction of its first end.
    pub angle1: Angle,
    pub front: Room,
    pub back: Option<Room>,
}

/// The edges of the upper and lower texture (`pixhigh` and so on). They keep
/// their values when a wall has such a texture, but one so low that the
/// original does not compute its edge.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Edges {
    high: Fixed,
    highstep: Fixed,
    low: Fixed,
    lowstep: Fixed,
}

/// How much the scale of a wall changes from one column to the next. The
/// original does not compute it for a wall of one column and takes what the
/// last wall left. That moves only `Edges`, after the column is drawn, but a
/// later wall may use those.
#[derive(Debug, Clone)]
pub(super) struct ScaleSteps {
    /// `rw_scalestep`
    current: Fixed,
    /// `scalestep` in each place of `drawsegs`, from this or an older frame.
    drawsegs: [Fixed; MAXDRAWSEGS],
}

impl ScaleSteps {
    pub fn new() -> ScaleSteps {
        ScaleSteps {
            current: 0,
            drawsegs: [0; MAXDRAWSEGS],
        }
    }
}

/// A part of a wall while its columns are drawn (`rw_x` and so on).
#[derive(Debug, Default)]
struct Wall {
    x: i32,
    stopx: i32,
    centerangle: Angle,
    offset: Fixed,
    distance: Fixed,
    scale: Fixed,
    scalestep: Fixed,
    /// Texture numbers; 0 is none.
    midtexture: usize,
    toptexture: usize,
    bottomtexture: usize,
    midtexturemid: Fixed,
    toptexturemid: Fixed,
    bottomtexturemid: Fixed,
    maskedtexturecol: Option<isize>,
    markfloor: bool,
    markceiling: bool,
    topfrac: Fixed,
    topstep: Fixed,
    bottomfrac: Fixed,
    bottomstep: Fixed,
    /// `walllights`: a row of `scalelight`.
    lights: usize,
}

/// `dc_iscale`: the original divides by the scale and does not survive 0.
fn inverse(scale: Fixed) -> Result<Fixed, String> {
    u32::MAX
        .checked_div(scale as u32)
        .map(|s| s as Fixed)
        .ok_or_else(|| "division by zero".into())
}

fn texture(number: i16) -> usize {
    usize::try_from(number).unwrap_or(0)
}

impl Renderer {
    /// `R_ScaleFromGlobalAngle`: the size of a wall in one direction.
    fn scale_from_global_angle(&self, angle: Angle, normal: Angle, distance: Fixed) -> Fixed {
        let sine = |from: Angle| {
            let angle = ANG90.wrapping_add(angle.wrapping_sub(from));
            FINESINE[(angle >> ANGLETOFINESHIFT) as usize]
        };
        let num = fixed::mul(self.size.projection, sine(normal)) << self.size.detailshift;
        let den = fixed::mul(distance, sine(self.eye.angle));
        if den > num >> FRACBITS {
            fixed::div(num, den).clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    /// The row of `scalelight` for a wall. Walls along an axis are a little
    /// darker or brighter.
    fn wall_lights(&self, game: &Game, seg: usize, light: i32) -> usize {
        let level = &game.level;
        let seg = &level.segs[seg];
        let (v1, v2) = (level.vertexes[seg.v1], level.vertexes[seg.v2]);
        let change = if v1.y == v2.y {
            -1
        } else if v1.x == v2.x {
            1
        } else {
            0
        };
        self.light_row(light, change)
    }

    /// The light table for a wall of this size.
    fn wall_colormap(&self, lights: usize, scale: Fixed) -> usize {
        // A negative scale counts as a large one.
        let i = ((scale >> LIGHTSCALESHIFT) as u32 as usize).min(MAXLIGHTSCALE - 1);
        self.eye
            .fixedcolormap
            .unwrap_or_else(|| self.size.scalelight[lights][i].into())
    }

    /// Room for `count` openings from column `x` on. Too many are an error
    /// only when the planes are drawn.
    fn take_openings(&mut self, x: i32, count: usize) -> isize {
        let at = self.lastopening;
        self.lastopening += count;
        if self.openings.len() < self.lastopening {
            self.openings.resize(self.lastopening, 0);
        }
        at as isize - x as isize
    }

    /// Row limits for column `x` of a clip.
    pub(super) fn clip_at(&self, clip: Option<Clip>, x: i32) -> i32 {
        match clip {
            Some(Clip::NegOne) | None => -1,
            Some(Clip::ViewHeight) => self.size.height,
            Some(Clip::Openings(at)) => self.openings[(at + x as isize) as usize].into(),
        }
    }

    /// `R_StoreWallRange`: draws the columns `start` to `stop` of a wall and
    /// remembers it in `drawsegs`.
    pub(super) fn store_wall_range(
        &mut self,
        game: &mut Game,
        screen: &mut [u8],
        line: WallLine,
        start: i32,
        stop: i32,
    ) -> Result<(), String> {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return Ok(());
        }
        if start >= self.size.width || start > stop {
            return Err(format!("Bad R_RenderWallRange: {start} to {stop}"));
        }
        let seg = game.level.segs[line.seg];
        let side = game.level.sides[seg.sidedef];
        let v1 = game.level.vertexes[seg.v1];
        game.level.lines[seg.linedef].flags |= ML_MAPPED;
        let flags = game.level.lines[seg.linedef].flags;
        let (front, viewz) = (line.front, self.eye.z);

        let normal = seg.angle.wrapping_add(ANG90);
        let to_normal = normal.wrapping_sub(line.angle1);
        let hyp = self.point_to_dist(v1.x, v1.y);
        let sine = |angle: Angle| FINESINE[(angle >> ANGLETOFINESHIFT) as usize];
        let aside = ((to_normal as i32).wrapping_abs() as Angle).min(ANG90);
        let distance = fixed::mul(hyp, sine(ANG90 - aside));

        let scale_at = |x: i32| {
            let angle = self.size.xtoviewangle[x as usize].wrapping_add(self.eye.angle);
            self.scale_from_global_angle(angle, normal, distance)
        };
        let scale1 = scale_at(start);
        let scale2 = if stop > start {
            let scale2 = scale_at(stop);
            self.steps.current = (scale2 - scale1) / (stop - start);
            self.steps.drawsegs[self.drawsegs.len()] = self.steps.current;
            scale2
        } else {
            scale1
        };
        let scalestep = self.steps.current;

        let mut w = Wall {
            x: start,
            stopx: stop + 1,
            distance,
            scale: scale1,
            scalestep,
            ..Wall::default()
        };
        let mut ds = DrawSeg {
            seg: line.seg,
            x1: start,
            x2: stop,
            scale1,
            scale2,
            scalestep: self.steps.drawsegs[self.drawsegs.len()],
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: None,
            sprbottomclip: None,
            maskedtexturecol: None,
        };
        let translate = |t: i16| game.texture_translation[texture(t)];
        // The height of the texture that is named, not of the one drawn.
        let height = |t: i16| game.textures.get(texture(t)).fixed_height();

        let mut worldtop = front.ceiling.wrapping_sub(viewz);
        let mut worldbottom = front.floor.wrapping_sub(viewz);
        let mut world_back = None;
        match line.back {
            None => {
                w.midtexture = translate(side.midtexture);
                (w.markfloor, w.markceiling) = (true, true);
                let top = if flags & ML_DONTPEGBOTTOM != 0 {
                    front
                        .floor
                        .wrapping_add(height(side.midtexture))
                        .wrapping_sub(viewz)
                } else {
                    worldtop
                };
                w.midtexturemid = top.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_BOTTOM | SIL_TOP;
                ds.sprtopclip = Some(Clip::ViewHeight);
                ds.sprbottomclip = Some(Clip::NegOne);
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(back) => {
                if front.floor > back.floor {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = front.floor;
                } else if back.floor > viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = i32::MAX;
                }
                if front.ceiling < back.ceiling {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = front.ceiling;
                } else if back.ceiling < viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = i32::MIN;
                }
                if back.ceiling <= front.floor {
                    ds.sprbottomclip = Some(Clip::NegOne);
                    ds.bsilheight = i32::MAX;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if back.floor >= front.ceiling {
                    ds.sprtopclip = Some(Clip::ViewHeight);
                    ds.tsilheight = i32::MIN;
                    ds.silhouette |= SIL_TOP;
                }

                let worldhigh = back.ceiling.wrapping_sub(viewz);
                let worldlow = back.floor.wrapping_sub(viewz);
                // Under the sky the height can change without a wall.
                if front.ceilingpic == game.sky_flat && back.ceilingpic == game.sky_flat {
                    worldtop = worldhigh;
                }
                let closed = back.ceiling <= front.floor || back.floor >= front.ceiling;
                w.markfloor = closed
                    || worldlow != worldbottom
                    || back.floorpic != front.floorpic
                    || back.light != front.light;
                w.markceiling = closed
                    || worldhigh != worldtop
                    || back.ceilingpic != front.ceilingpic
                    || back.light != front.light;

                if worldhigh < worldtop {
                    w.toptexture = translate(side.toptexture);
                    let top = if flags & ML_DONTPEGTOP != 0 {
                        worldtop
                    } else {
                        back.ceiling
                            .wrapping_add(height(side.toptexture))
                            .wrapping_sub(viewz)
                    };
                    w.toptexturemid = top.wrapping_add(side.rowoffset);
                }
                if worldlow > worldbottom {
                    w.bottomtexture = translate(side.bottomtexture);
                    let top = if flags & ML_DONTPEGBOTTOM != 0 {
                        worldtop
                    } else {
                        worldlow
                    };
                    w.bottomtexturemid = top.wrapping_add(side.rowoffset);
                }
                if side.midtexture != 0 {
                    let at = self.take_openings(start, (w.stopx - start) as usize);
                    w.maskedtexturecol = Some(at);
                    ds.maskedtexturecol = Some(at);
                }
                world_back = Some((worldhigh, worldlow));
            }
        }

        if w.textured() {
            let mut aside = to_normal;
            if aside > ANG180 {
                aside = aside.wrapping_neg();
            }
            let along = fixed::mul(hyp, sine(aside.min(ANG90)));
            w.offset = if to_normal < ANG180 {
                along.wrapping_neg()
            } else {
                along
            }
            .wrapping_add(side.textureoffset)
            .wrapping_add(seg.offset);
            w.centerangle = ANG90.wrapping_add(self.eye.angle).wrapping_sub(normal);
            w.lights = self.wall_lights(game, line.seg, front.light);
        }

        // A floor above the eye or a ceiling below it is not visible.
        if front.floor >= viewz {
            w.markfloor = false;
        }
        if front.ceiling <= viewz && front.ceilingpic != game.sky_flat {
            w.markceiling = false;
        }

        let center = self.size.centeryfrac >> 4;
        let edge = |world: Fixed| {
            (
                center.wrapping_sub(fixed::mul(world, scale1)),
                fixed::mul(scalestep, world).wrapping_neg(),
            )
        };
        worldtop >>= 4;
        worldbottom >>= 4;
        (w.topfrac, w.topstep) = edge(worldtop);
        (w.bottomfrac, w.bottomstep) = edge(worldbottom);
        if let Some((high, low)) = world_back {
            let (high, low) = (high >> 4, low >> 4);
            if high < worldtop {
                (self.edges.high, self.edges.highstep) = edge(high);
            }
            if low > worldbottom {
                (self.edges.low, self.edges.lowstep) = edge(low);
            }
        }

        if w.markceiling {
            if let Some(p) = self.ceilingplane {
                self.ceilingplane = Some(self.planes.check(p, start, stop)?);
            }
        }
        if w.markfloor {
            if let Some(p) = self.floorplane {
                self.floorplane = Some(self.planes.check(p, start, stop)?);
            }
        }
        self.render_seg_loop(game, screen, &mut w)?;

        // Keep the limits for what is drawn behind this wall.
        let masked = w.maskedtexturecol.is_some();
        let columns = start as usize..w.stopx as usize;
        if (ds.silhouette & SIL_TOP != 0 || masked) && ds.sprtopclip.is_none() {
            let at = self.take_openings(start, columns.len());
            let from = (at + start as isize) as usize;
            self.openings[from..from + columns.len()]
                .copy_from_slice(&self.ceilingclip[columns.clone()]);
            ds.sprtopclip = Some(Clip::Openings(at));
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || masked) && ds.sprbottomclip.is_none() {
            let at = self.take_openings(start, columns.len());
            let from = (at + start as isize) as usize;
            self.openings[from..from + columns.len()].copy_from_slice(&self.floorclip[columns]);
            ds.sprbottomclip = Some(Clip::Openings(at));
        }
        if masked && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if masked && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.drawsegs.push(ds);
        Ok(())
    }

    /// `R_RenderSegLoop`: draws a wall column by column, and marks the floor
    /// and ceiling next to it.
    fn render_seg_loop(
        &mut self,
        game: &Game,
        screen: &mut [u8],
        w: &mut Wall,
    ) -> Result<(), String> {
        while w.x < w.stopx {
            let x = w.x as usize;
            let above = i32::from(self.ceilingclip[x]);
            let below = i32::from(self.floorclip[x]);

            let yl = (w.topfrac.wrapping_add(HEIGHTUNIT - 1) >> HEIGHTBITS).max(above + 1);
            if w.markceiling {
                let (top, bottom) = (above + 1, (yl - 1).min(below - 1));
                if let (true, Some(p)) = (top <= bottom, self.ceilingplane) {
                    self.planes.list[p].mark(w.x, top, bottom);
                }
            }
            let yh = (w.bottomfrac >> HEIGHTBITS).min(below - 1);
            if w.markfloor {
                let (top, bottom) = ((yh + 1).max(above + 1), below - 1);
                if let (true, Some(p)) = (top <= bottom, self.floorplane) {
                    self.planes.list[p].mark(w.x, top, bottom);
                }
            }

            let mut texturecolumn = 0;
            let mut c = WallColumn {
                x: w.x,
                yl,
                yh,
                iscale: 0,
                texturemid: w.midtexturemid,
                colormap: 0,
                source: Column::new(&[], 0),
            };
            if w.textured() {
                let angle = w.centerangle.wrapping_add(self.size.xtoviewangle[x]);
                let tangent = tangent((angle >> ANGLETOFINESHIFT) as usize);
                texturecolumn =
                    w.offset.wrapping_sub(fixed::mul(tangent, w.distance)) >> FRACBITS;
                c.colormap = self.wall_colormap(w.lights, w.scale);
                c.iscale = inverse(w.scale)?;
            }
            let source = |texture| game.textures.column(&game.wad, texture, texturecolumn);

            if w.midtexture != 0 {
                c.source = source(w.midtexture)?;
                self.draw_column(screen, &c)?;
                self.ceilingclip[x] = self.size.height as i16;
                self.floorclip[x] = -1;
            } else {
                if w.toptexture != 0 {
                    let mid = (self.edges.high >> HEIGHTBITS).min(below - 1);
                    self.edges.high = self.edges.high.wrapping_add(self.edges.highstep);
                    if mid >= yl {
                        c.yh = mid;
                        c.texturemid = w.toptexturemid;
                        c.source = source(w.toptexture)?;
                        self.draw_column(screen, &c)?;
                        self.ceilingclip[x] = mid as i16;
                    } else {
                        self.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if w.markceiling {
                    self.ceilingclip[x] = (yl - 1) as i16;
                }

                if w.bottomtexture != 0 {
                    let mid = (self.edges.low.wrapping_add(HEIGHTUNIT - 1) >> HEIGHTBITS)
                        .max(i32::from(self.ceilingclip[x]) + 1);
                    self.edges.low = self.edges.low.wrapping_add(self.edges.lowstep);
                    if mid <= yh {
                        (c.yl, c.yh) = (mid, yh);
                        c.texturemid = w.bottomtexturemid;
                        c.source = source(w.bottomtexture)?;
                        self.draw_column(screen, &c)?;
                        self.floorclip[x] = mid as i16;
                    } else {
                        self.floorclip[x] = (yh + 1) as i16;
                    }
                } else if w.markfloor {
                    self.floorclip[x] = (yh + 1) as i16;
                }

                if let Some(at) = w.maskedtexturecol {
                    self.openings[(at + x as isize) as usize] = texturecolumn as i16;
                }
            }
            w.scale = w.scale.wrapping_add(w.scalestep);
            w.topfrac = w.topfrac.wrapping_add(w.topstep);
            w.bottomfrac = w.bottomfrac.wrapping_add(w.bottomstep);
            w.x += 1;
        }
        Ok(())
    }

    /// `R_RenderMaskedSegRange`: draws those columns of a drawseg's middle
    /// texture, if it has one, that are not drawn yet.
    pub(super) fn render_masked_seg_range(
        &mut self,
        game: &Game,
        screen: &mut [u8],
        drawseg: usize,
        x1: i32,
        x2: i32,
    ) -> Result<(), String> {
        let ds = self.drawsegs[drawseg].clone();
        let Some(columns) = ds.maskedtexturecol else {
            return Ok(());
        };
        self.steps.current = ds.scalestep;
        let seg = &game.level.segs[ds.seg];
        let side = &game.level.sides[seg.sidedef];
        let Some(back) = seg.backsector else {
            return Ok(());
        };
        let front = Room::from(game.level.sector(seg.frontsector));
        let back = Room::from(game.level.sector(back));
        let number = game.texture_translation[texture(side.midtexture)];
        let lights = self.wall_lights(game, ds.seg, front.light);

        let flags = game.level.lines[seg.linedef].flags;
        let top = if flags & ML_DONTPEGBOTTOM != 0 {
            let height = game.textures.get(number).fixed_height();
            front.floor.max(back.floor).wrapping_add(height)
        } else {
            front.ceiling.min(back.ceiling)
        };
        let texturemid = top.wrapping_sub(self.eye.z).wrapping_add(side.rowoffset);

        for x in x1..=x2 {
            let at = (columns + x as isize) as usize;
            let column = self.openings[at];
            if column == DRAWN {
                continue;
            }
            let scale = ds
                .scale1
                .wrapping_add((x - ds.x1).wrapping_mul(ds.scalestep));
            let source = game.textures.column(&game.wad, number, column.into())?;
            let c = WallColumn {
                x,
                yl: 0,
                yh: 0,
                iscale: inverse(scale)?,
                texturemid,
                colormap: self.wall_colormap(lights, scale),
                source: source.offset(-3),
            };
            let limits = (
                self.clip_at(ds.sprtopclip, x),
                self.clip_at(ds.sprbottomclip, x),
            );
            self.draw_masked_column(screen, c, scale, limits, Paint::Plain)?;
            self.openings[at] = DRAWN;
        }
        Ok(())
    }

    /// `R_DrawMaskedColumn`: draws the posts that start at `c.source`, between
    /// the rows `above` and `below`.
    pub(super) fn draw_masked_column(
        &mut self,
        screen: &mut [u8],
        c: WallColumn,
        scale: Fixed,
        (above, below): (i32, i32),
        paint: Paint,
    ) -> Result<(), String> {
        let topscreen = self
            .size
            .centeryfrac
            .wrapping_sub(fixed::mul(c.texturemid, scale));
        for post in c.source.posts() {
            let top = topscreen.wrapping_add(scale.wrapping_mul(post.top));
            let bottom = top.wrapping_add(scale.wrapping_mul(post.length));
            let c = WallColumn {
                yl: (top.wrapping_add(FRACUNIT - 1) >> FRACBITS).max(above + 1),
                yh: (bottom.wrapping_sub(1) >> FRACBITS).min(below - 1),
                texturemid: c.texturemid.wrapping_sub(post.top << FRACBITS),
                source: post.pixels,
                ..c
            };
            self.paint_column(screen, &c, paint)?;
        }
        Ok(())
    }
}

/// `finetangent`, and what the original reads past its end.
fn tangent(angle: usize) -> Fixed {
    match FINETANGENT.get(angle) {
        Some(&tangent) => tangent,
        None => AFTER_FINETANGENT[angle - FINETANGENT.len()] as Fixed,
    }
}

impl Wall {
    /// `segtextured`
    fn textured(&self) -> bool {
        self.midtexture != 0
            || self.toptexture != 0
            || self.bottomtexture != 0
            || self.maskedtexturecol.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tangents_go_on_behind_the_table() {
        assert_eq!(tangent(4095), 170_910_304);
        // The text of a message, "Disconnected from server".
        let text: Vec<u8> = (4096..4100).flat_map(|n| tangent(n).to_le_bytes()).collect();
        assert_eq!(text, b"Disconnected fro");
        // Every fine angle has a number.
        assert_eq!(FINETANGENT.len() + AFTER_FINETANGENT.len(), 1 << (32 - ANGLETOFINESHIFT));
    }
}
