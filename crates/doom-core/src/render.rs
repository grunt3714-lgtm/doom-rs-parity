//! The 3D view (`r_main.c`, `r_bsp.c`): the tables that depend on the size of
//! the view, and the walk through the level from near to far. Walls are in
//! `segs`, floors, ceilings and the sky in `planes`, things in `things`, pixels
//! in `draw`.
//!
//! Errors are the original's fatal errors. What it keeps in global variables
//! from one wall or frame to the next, and may use again, is in `Renderer`.

mod beyond;
mod draw;
mod planes;
mod segs;
mod things;

pub use segs::{Clip, DrawSeg, SIL_BOTTOM, SIL_TOP};

use crate::{
    fixed::{self, Fixed, FRACBITS, FRACUNIT},
    game::Game,
    level::{Sector, BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP, NF_SUBSECTOR},
    sprites::{Sprites, SPRITE_NAMES},
    tables::{
        finecosine, point_to_angle2, Angle, ANG180, ANG90, ANGLETOFINESHIFT, FINEANGLES, FINESINE,
        FINETANGENT,
    },
    textures,
    video::{HEIGHT, WIDTH},
    wad::Wad,
};
use planes::Planes;

/// `FIELDOFVIEW`, in fine angles.
const FIELDOFVIEW: usize = 2048;

const LIGHTLEVELS: usize = 16;
const LIGHTSEGSHIFT: u32 = 4;
const MAXLIGHTSCALE: usize = 48;
const LIGHTSCALESHIFT: u32 = 12;
const MAXLIGHTZ: usize = 128;
const LIGHTZSHIFT: u32 = 20;
const NUMCOLORMAPS: i32 = 32;
const DISTMAP: i32 = 2;

/// The original has room for more, but stops with an error after a subsector
/// that leaves more than this.
const MAX_SOLID_SEGS: usize = 32;

/// The size of the view and everything computed from it
/// (`R_ExecuteSetViewSize`).
#[derive(Debug, Clone)]
struct ViewSize {
    /// In columns: half the pixels in low detail.
    width: i32,
    height: i32,
    /// 1 in low detail, where every column is two pixels wide.
    detailshift: u32,
    /// `viewwindowx`, `viewwindowy`: where on the screen the view starts.
    window: (i32, i32),
    centery: i32,
    centerxfrac: Fixed,
    centeryfrac: Fixed,
    projection: Fixed,
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    clipangle: Angle,
    viewangletox: Vec<i32>,
    xtoviewangle: [Angle; WIDTH + 1],
    yslope: [Fixed; HEIGHT],
    distscale: [Fixed; WIDTH],
    /// The number of the light table for a light level and a scale.
    scalelight: [[u8; MAXLIGHTSCALE]; LIGHTLEVELS],
}

/// Where the view is on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    /// `viewwindowx`, `viewwindowy`
    pub x: i32,
    pub y: i32,
    /// `viewwidth`: in low detail half of `width`.
    pub columns: i32,
    /// `scaledviewwidth`
    pub width: i32,
    pub height: i32,
}

/// The darkest table of a light level, before distance makes it brighter.
fn start_map(light: usize) -> i32 {
    (LIGHTLEVELS - 1 - light) as i32 * 2 * NUMCOLORMAPS / LIGHTLEVELS as i32
}

impl ViewSize {
    fn new(blocks: i32, low_detail: bool) -> ViewSize {
        let (scaled_width, height) = if blocks == 11 {
            (WIDTH as i32, HEIGHT as i32)
        } else {
            (blocks * 32, (blocks * 168 / 10) & !7)
        };
        let detailshift = u32::from(low_detail);
        let width = scaled_width >> detailshift;
        let centery = height / 2;
        let centerxfrac = (width / 2) << FRACBITS;
        let mut v = ViewSize {
            width,
            height,
            detailshift,
            window: (
                (WIDTH as i32 - scaled_width) >> 1,
                if scaled_width == WIDTH as i32 {
                    0
                } else {
                    // Above the status bar.
                    (HEIGHT as i32 - 32 - height) >> 1
                },
            ),
            centery,
            centerxfrac,
            centeryfrac: centery << FRACBITS,
            projection: centerxfrac,
            pspritescale: FRACUNIT * width / WIDTH as i32,
            pspriteiscale: FRACUNIT * WIDTH as i32 / width,
            clipangle: 0,
            viewangletox: Vec::new(),
            xtoviewangle: [0; WIDTH + 1],
            yslope: [0; HEIGHT],
            distscale: [0; WIDTH],
            scalelight: [[0; MAXLIGHTSCALE]; LIGHTLEVELS],
        };
        v.init_texture_mapping();

        let half_width = (width << detailshift) / 2 * FRACUNIT;
        for (y, slope) in v.yslope.iter_mut().enumerate().take(height as usize) {
            let dy = ((y as i32 - height / 2) << FRACBITS) + FRACUNIT / 2;
            *slope = fixed::div(half_width, dy.abs());
        }
        for x in 0..width as usize {
            let cos = finecosine((v.xtoviewangle[x] >> ANGLETOFINESHIFT) as usize);
            v.distscale[x] = fixed::div(FRACUNIT, cos.abs());
        }
        for (light, row) in v.scalelight.iter_mut().enumerate() {
            for (scale, map) in row.iter_mut().enumerate() {
                let brighter = scale as i32 * WIDTH as i32 / (width << detailshift) / DISTMAP;
                *map = (start_map(light) - brighter).clamp(0, NUMCOLORMAPS - 1) as u8;
            }
        }
        v
    }

    /// `R_InitTextureMapping`: from view angles to columns and back.
    fn init_texture_mapping(&mut self) {
        let width = self.width;
        let focal = fixed::div(
            self.centerxfrac,
            FINETANGENT[FINEANGLES / 4 + FIELDOFVIEW / 2],
        );
        self.viewangletox = FINETANGENT
            .iter()
            .map(|&tangent| {
                if tangent > FRACUNIT * 2 {
                    -1
                } else if tangent < -FRACUNIT * 2 {
                    width + 1
                } else {
                    let t = fixed::mul(tangent, focal);
                    ((self.centerxfrac - t + FRACUNIT - 1) >> FRACBITS).clamp(-1, width + 1)
                }
            })
            .collect();
        for x in 0..=width {
            // The table falls from left to right, so this is the first angle
            // that is not to the right of `x`.
            let i = self.viewangletox.iter().take_while(|&&t| t > x).count();
            self.xtoviewangle[x as usize] = ((i as Angle) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for t in &mut self.viewangletox {
            *t = (*t).clamp(0, width);
        }
        self.clipangle = self.xtoviewangle[0];
    }

    /// `viewangletox` for an angle relative to the view, inside `clipangle`.
    fn column_at(&self, angle: Angle) -> i32 {
        self.viewangletox[(angle.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize]
    }
}

/// `R_InitLightTables`: the light table for a light level and a distance.
fn distance_lights() -> [[u8; MAXLIGHTZ]; LIGHTLEVELS] {
    let mut out = [[0; MAXLIGHTZ]; LIGHTLEVELS];
    for (light, row) in out.iter_mut().enumerate() {
        for (z, map) in row.iter_mut().enumerate() {
            let distance = (z as i32 + 1) << LIGHTZSHIFT;
            let scale = fixed::div(WIDTH as i32 / 2 * FRACUNIT, distance) >> LIGHTSCALESHIFT;
            *map = (start_map(light) - scale / DISTMAP).clamp(0, NUMCOLORMAPS - 1) as u8;
        }
    }
    out
}

/// Where the player looks from (`R_SetupFrame`).
#[derive(Debug, Clone, Copy, Default)]
struct Eye {
    x: Fixed,
    y: Fixed,
    z: Fixed,
    angle: Angle,
    extralight: i32,
    /// The one light table for everything, if there is one.
    fixedcolormap: Option<usize>,
}

/// What the renderer needs of a sector.
#[derive(Debug, Clone, Copy)]
struct Room {
    floor: Fixed,
    ceiling: Fixed,
    floorpic: i32,
    ceilingpic: i32,
    light: i32,
}

impl From<&Sector> for Room {
    fn from(s: &Sector) -> Room {
        Room {
            floor: s.floorheight,
            ceiling: s.ceilingheight,
            floorpic: s.floorpic.into(),
            ceilingpic: s.ceilingpic.into(),
            light: s.lightlevel.into(),
        }
    }
}

/// Columns that solid walls hide (`cliprange_t`), both ends included.
#[derive(Debug, Clone, Copy)]
struct ClipRange {
    first: i32,
    last: i32,
}

/// Draws the view of a player.
#[derive(Debug, Clone)]
pub struct Renderer {
    colormaps: Vec<u8>,
    zlight: [[u8; MAXLIGHTZ]; LIGHTLEVELS],
    size: ViewSize,
    eye: Eye,
    /// `solidsegs` up to `newend`, from left to right.
    solid: Vec<ClipRange>,
    planes: Planes,
    /// `floorplane`, `ceilingplane`: indices of visplanes.
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    /// `drawsegs`: the walls drawn in this frame, for clipping what is drawn
    /// after them.
    drawsegs: Vec<DrawSeg>,
    /// Clipping and texture columns that drawsegs point to.
    openings: Vec<i16>,
    lastopening: usize,
    /// The first row that is taken in each column, from below and above.
    floorclip: [i16; WIDTH],
    ceilingclip: [i16; WIDTH],
    edges: segs::Edges,
    steps: segs::ScaleSteps,
    sprites: Sprites,
    /// `vissprites`: the things that may be visible in this frame.
    vissprites: Vec<things::VisSprite>,
    /// The sectors whose things have been noted in this frame (`validcount`).
    sectors_seen: Vec<bool>,
    /// The place in the pattern of the shadow effect. It goes on from frame to
    /// frame.
    fuzzpos: usize,
}

impl Renderer {
    /// `blocks` (3 to 11) is the size of the view, `screenblocks`.
    pub fn new(wad: &Wad, blocks: i32, low_detail: bool) -> Result<Renderer, String> {
        let mut colormaps = textures::colormaps(wad)?.to_vec();
        // The 32 light levels, invulnerability and an unused one.
        colormaps.resize(colormaps.len().max(34 * 256), 0);
        Ok(Renderer {
            colormaps,
            zlight: distance_lights(),
            size: ViewSize::new(blocks, low_detail),
            eye: Eye::default(),
            solid: Vec::new(),
            planes: Planes::new(),
            floorplane: None,
            ceilingplane: None,
            drawsegs: Vec::new(),
            openings: Vec::new(),
            lastopening: 0,
            floorclip: [0; WIDTH],
            ceilingclip: [0; WIDTH],
            edges: segs::Edges::default(),
            steps: segs::ScaleSteps::new(),
            sprites: Sprites::new(wad, &SPRITE_NAMES)?,
            vissprites: Vec::new(),
            sectors_seen: Vec::new(),
            fuzzpos: 0,
        })
    }

    /// `R_ExecuteSetViewSize`
    pub fn set_view_size(&mut self, blocks: i32, low_detail: bool) {
        self.size = ViewSize::new(blocks, low_detail);
    }

    pub fn window(&self) -> Window {
        let size = &self.size;
        Window {
            x: size.window.0,
            y: size.window.1,
            columns: size.width,
            width: size.width << size.detailshift,
            height: size.height,
        }
    }

    /// `R_RenderPlayerView`: draws what the player sees on the screen, and
    /// marks the lines that are seen for the automap.
    pub fn render_player_view(&mut self, game: &mut Game, screen: &mut [u8]) -> Result<(), String> {
        self.setup_frame(game)?;
        // `R_ClearClipSegs`
        self.solid.clear();
        self.solid.push(ClipRange {
            first: -0x7fff_ffff,
            last: -1,
        });
        self.solid.push(ClipRange {
            first: self.size.width,
            last: 0x7fff_ffff,
        });
        self.drawsegs.clear();
        self.clear_planes();
        self.vissprites.clear();
        self.sectors_seen.clear();
        self.sectors_seen.resize(game.level.sectors.len(), false);

        match game.level.nodes.len() {
            0 => self.subsector(game, screen, 0)?,
            n => self.bsp_node(game, screen, n - 1)?,
        }
        self.draw_planes(game, screen)?;
        self.draw_masked(game, screen)
    }

    /// `R_SetupFrame`
    fn setup_frame(&mut self, game: &Game) -> Result<(), String> {
        let player = &game.player;
        let mo = player
            .mo
            .and_then(|id| game.thinkers.mobj(id))
            .ok_or("the player has no thing")?;
        self.eye = Eye {
            x: mo.x,
            y: mo.y,
            z: player.viewz,
            angle: mo.angle,
            extralight: player.extralight,
            fixedcolormap: usize::try_from(player.fixedcolormap)
                .ok()
                .filter(|&n| n != 0),
        };
        Ok(())
    }

    /// `R_PointToAngle`
    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle2(self.eye.x, self.eye.y, x, y)
    }

    /// `R_PointToDist`
    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let dx = x.wrapping_sub(self.eye.x).wrapping_abs();
        let dy = y.wrapping_sub(self.eye.y).wrapping_abs();
        let (dx, dy) = (dx.max(dy), dx.min(dy));
        let slope = if dx == 0 { 0 } else { fixed::div(dy, dx) };
        let angle = crate::tables::TANTOANGLE[(slope >> crate::tables::DBITS) as usize] + ANG90;
        fixed::div(dx, FINESINE[(angle >> ANGLETOFINESHIFT) as usize])
    }

    /// The row of `scalelight` or `zlight` for a light level.
    fn light_row(&self, light: i32, change: i32) -> usize {
        ((light >> LIGHTSEGSHIFT) + self.eye.extralight + change).clamp(0, LIGHTLEVELS as i32 - 1)
            as usize
    }

    /// The columns between two directions, if any of them are in the view: the
    /// clipping that `R_AddLine` and `R_CheckBBox` share. `angle1` is on the
    /// left. The right end is not included.
    fn clip_to_view(&self, angle1: Angle, angle2: Angle) -> Option<(i32, i32)> {
        let clip = self.size.clipangle;
        let span = angle1.wrapping_sub(angle2);
        let mut angle1 = angle1.wrapping_sub(self.eye.angle);
        let mut angle2 = angle2.wrapping_sub(self.eye.angle);
        let past = angle1.wrapping_add(clip);
        if past > 2 * clip {
            if past - 2 * clip >= span {
                return None;
            }
            angle1 = clip;
        }
        let past = clip.wrapping_sub(angle2);
        if past > 2 * clip {
            if past - 2 * clip >= span {
                return None;
            }
            angle2 = clip.wrapping_neg();
        }
        let (x1, x2) = (self.size.column_at(angle1), self.size.column_at(angle2));
        (x1 != x2).then_some((x1, x2))
    }

    /// `R_ClipSolidWallSegment`: draws the parts of a wall that are not
    /// hidden; the wall then hides what is behind it.
    fn clip_solid(
        &mut self,
        game: &mut Game,
        screen: &mut [u8],
        wall: segs::WallLine,
        first: i32,
        last: i32,
    ) -> Result<(), String> {
        // The first range that touches this one. The last range of the list
        // always does.
        let start = self.first_touching(first);
        let range = self.solid[start];
        if first < range.first {
            if last < range.first - 1 {
                self.store_wall_range(game, screen, wall, first, last)?;
                self.solid.insert(start, ClipRange { first, last });
                return Ok(());
            }
            self.store_wall_range(game, screen, wall, first, range.first - 1)?;
            self.solid[start].first = first;
        }
        if last <= range.last {
            return Ok(());
        }
        let mut next = start;
        loop {
            let gap = self.solid[next].last + 1;
            match self.solid.get(next + 1) {
                Some(&after) if last >= after.first - 1 => {
                    self.store_wall_range(game, screen, wall, gap, after.first - 1)?;
                    next += 1;
                    if last <= after.last {
                        self.solid[start].last = after.last;
                        break;
                    }
                }
                _ => {
                    self.store_wall_range(game, screen, wall, gap, last)?;
                    self.solid[start].last = last;
                    break;
                }
            }
        }
        if next != start {
            self.solid.drain(start + 1..=next);
            // The original copies one range too many. It lies behind the last
            // real one, so it hides nothing, but it counts for the limit.
            self.solid.push(ClipRange {
                first: 0x7fff_ffff,
                last: 0x7fff_ffff,
            });
        }
        Ok(())
    }

    /// `R_ClipPassWallSegment`: draws the parts of a wall with an opening that
    /// are not hidden.
    fn clip_pass(
        &mut self,
        game: &mut Game,
        screen: &mut [u8],
        wall: segs::WallLine,
        first: i32,
        last: i32,
    ) -> Result<(), String> {
        let mut start = self.first_touching(first);
        let range = self.solid[start];
        if first < range.first {
            if last < range.first - 1 {
                return self.store_wall_range(game, screen, wall, first, last);
            }
            self.store_wall_range(game, screen, wall, first, range.first - 1)?;
        }
        if last <= range.last {
            return Ok(());
        }
        loop {
            let gap = self.solid[start].last + 1;
            match self.solid.get(start + 1) {
                Some(&after) if last >= after.first - 1 => {
                    self.store_wall_range(game, screen, wall, gap, after.first - 1)?;
                    start += 1;
                    if last <= after.last {
                        return Ok(());
                    }
                }
                _ => return self.store_wall_range(game, screen, wall, gap, last),
            }
        }
    }

    fn first_touching(&self, first: i32) -> usize {
        self.solid
            .iter()
            .position(|r| r.last >= first - 1)
            .unwrap_or(self.solid.len() - 1)
    }

    /// `R_AddLine`: draws a seg of the subsector `front`, where it is visible.
    fn add_line(
        &mut self,
        game: &mut Game,
        screen: &mut [u8],
        front: Room,
        seg: usize,
    ) -> Result<(), String> {
        let line = *game.level.segs.get(seg).ok_or("there is no such seg")?;
        let (v1, v2) = (game.level.vertexes[line.v1], game.level.vertexes[line.v2]);
        let angle1 = self.point_to_angle(v1.x, v1.y);
        let angle2 = self.point_to_angle(v2.x, v2.y);
        // The back is not drawn.
        if angle1.wrapping_sub(angle2) >= ANG180 {
            return Ok(());
        }
        let Some((x1, x2)) = self.clip_to_view(angle1, angle2) else {
            return Ok(());
        };
        let back = line.backsector.map(|s| Room::from(game.level.sector(s)));
        let wall = segs::WallLine {
            seg,
            angle1,
            front,
            back,
        };
        let Some(back) = back else {
            return self.clip_solid(game, screen, wall, x1, x2 - 1);
        };
        // A closed door.
        if back.ceiling <= front.floor || back.floor >= front.ceiling {
            return self.clip_solid(game, screen, wall, x1, x2 - 1);
        }
        // A line that only triggers something: the same on both sides.
        if back.ceiling == front.ceiling
            && back.floor == front.floor
            && back.ceilingpic == front.ceilingpic
            && back.floorpic == front.floorpic
            && back.light == front.light
            && game.level.sides[line.sidedef].midtexture == 0
        {
            return Ok(());
        }
        self.clip_pass(game, screen, wall, x1, x2 - 1)
    }

    /// `R_CheckBBox`: whether anything in a box can be visible.
    fn check_bbox(&self, bbox: &[Fixed; 4]) -> bool {
        let (x, y) = (self.eye.x, self.eye.y);
        let boxx = if x <= bbox[BOXLEFT] {
            0
        } else if x < bbox[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if y >= bbox[BOXTOP] {
            0
        } else if y > bbox[BOXBOTTOM] {
            1
        } else {
            2
        };
        // The corners at the left and right edge as seen from here
        // (`checkcoord`).
        let (x1, y1, x2, y2) = match (boxx, boxy) {
            (0, 0) => (BOXRIGHT, BOXTOP, BOXLEFT, BOXBOTTOM),
            (1, 0) => (BOXRIGHT, BOXTOP, BOXLEFT, BOXTOP),
            (2, 0) => (BOXRIGHT, BOXBOTTOM, BOXLEFT, BOXTOP),
            (0, 1) => (BOXLEFT, BOXTOP, BOXLEFT, BOXBOTTOM),
            (1, 1) => return true,
            (2, 1) => (BOXRIGHT, BOXBOTTOM, BOXRIGHT, BOXTOP),
            (0, 2) => (BOXLEFT, BOXTOP, BOXRIGHT, BOXBOTTOM),
            (1, 2) => (BOXLEFT, BOXBOTTOM, BOXRIGHT, BOXBOTTOM),
            _ => (BOXLEFT, BOXBOTTOM, BOXRIGHT, BOXTOP),
        };
        let angle1 = self.point_to_angle(bbox[x1], bbox[y1]);
        let angle2 = self.point_to_angle(bbox[x2], bbox[y2]);
        // On the edge of the box.
        if angle1.wrapping_sub(angle2) >= ANG180 {
            return true;
        }
        let Some((x1, x2)) = self.clip_to_view(angle1, angle2) else {
            return false;
        };
        let last = x2 - 1;
        !self
            .solid
            .iter()
            .find(|r| r.last >= last)
            .is_some_and(|r| x1 >= r.first)
    }

    /// `R_Subsector`: draws the walls around a part of a sector and notes its
    /// floor and ceiling.
    fn subsector(&mut self, game: &mut Game, screen: &mut [u8], n: usize) -> Result<(), String> {
        let sub = *game
            .level
            .subsectors
            .get(n)
            .ok_or("R_Subsector: no such subsector")?;
        let front = Room::from(game.level.sector(sub.sector));
        let sky = game.sky_flat;
        self.floorplane = if front.floor < self.eye.z {
            Some(self.planes.find(front.floor, front.floorpic, front.light, sky)?)
        } else {
            None
        };
        self.ceilingplane = if front.ceiling > self.eye.z || front.ceilingpic == sky {
            Some(self.planes.find(front.ceiling, front.ceilingpic, front.light, sky)?)
        } else {
            None
        };
        self.add_sprites(game, sub.sector)?;

        let first = sub.firstline as usize;
        for seg in first..first + sub.numlines.max(0) as usize {
            self.add_line(game, screen, front, seg)?;
        }
        if self.solid.len() > MAX_SOLID_SEGS {
            return Err("R_Subsector: solidsegs overflow (vanilla may crash here)".into());
        }
        Ok(())
    }

    /// `R_RenderBSPNode`: draws the half of a node the eye is in, then the
    /// other half if it can be visible.
    fn bsp_node(&mut self, game: &mut Game, screen: &mut [u8], n: usize) -> Result<(), String> {
        let flag = usize::from(NF_SUBSECTOR);
        if n & flag != 0 {
            return self.subsector(game, screen, n & !flag);
        }
        let node = *game.level.nodes.get(n).ok_or("there is no such node")?;
        let side = node.point_on_side(self.eye.x, self.eye.y);
        self.bsp_node(game, screen, node.children[side].into())?;
        if self.check_bbox(&node.bbox[side ^ 1]) {
            self.bsp_node(game, screen, node.children[side ^ 1].into())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::tests::{room, PLAYER},
        level::ML_MAPPED,
        render::draw::WallColumn,
        stop::Stop,
        video::Column,
        wad::tests::build,
    };

    /// Light tables that make every pixel of a picture `color`.
    fn renderer(color: u8, blocks: i32, low_detail: bool) -> Renderer {
        let maps = vec![color; 34 * 256];
        let lumps: [(&[u8], &[u8]); 3] =
            [(b"COLORMAP", &maps), (b"S_START", b""), (b"S_END", b"")];
        let wad = Wad::new(build(b"IWAD", &lumps)).unwrap();
        Renderer::new(&wad, blocks, low_detail).unwrap()
    }

    #[test]
    fn view_sizes() {
        let v = ViewSize::new(9, false);
        assert_eq!((v.width, v.height, v.window), (288, 144, (16, 12)));
        // Straight ahead is the middle, and the edges are 45 degrees away.
        assert_eq!(v.column_at(0), 144);
        assert_eq!(v.column_at(v.clipangle), 0);
        assert_eq!(v.column_at(v.clipangle.wrapping_neg()), 288);
        assert_eq!(v.clipangle >> 24, 0x20);
        // Rows near the middle are far away.
        assert!(v.yslope[71] > v.yslope[0] && v.yslope[71] == v.yslope[72]);
        assert_eq!((v.scalelight[15][0], v.scalelight[0][0]), (0, 31));

        let v = ViewSize::new(10, true);
        assert_eq!((v.width, v.height, v.window), (160, 168, (0, 0)));
        assert_eq!(ViewSize::new(11, false).height, 200);
    }

    #[test]
    fn a_seen_wall_is_mapped_and_hides_what_is_behind() {
        // The only wall is west of the player, in a room open to the sky.
        for (angle, seen) in [(180, true), (0, false)] {
            let mut game = room(0, &[&[200, 128, angle, 1, 7]]);
            game.init_new(2, 1, 1).unwrap();
            game.player.viewz = 41 * FRACUNIT;
            // There is no picture of the weapon.
            game.player.psprites = Default::default();
            let mut r = renderer(7, 9, false);
            let mut screen = vec![0; WIDTH * HEIGHT];
            r.render_player_view(&mut game, &mut screen).unwrap();
            let mapped = game.level.lines.iter().map(|l| l.flags & ML_MAPPED != 0);
            assert_eq!(mapped.collect::<Vec<_>>(), [seen, false, false, false]);
            assert_eq!(r.drawsegs.len(), usize::from(seen));

            let at = |x: usize, y: usize| screen[y * WIDTH + x];
            // The floor is sky too, so it is the ceiling's visplane, and its
            // rows replace the ceiling's. It ends with the view.
            let sky = if seen { 7 } else { 0 };
            assert_eq!([at(15, 155), at(160, 155), at(160, 156)], [0, sky, 0]);
            assert_eq!(at(160, 12), 0);
        }
    }

    #[test]
    fn solid_walls_merge_and_one_range_too_many_is_kept() {
        let mut game = room(0, &[&[64, 64, 180, 1, 7]]);
        game.init_new(2, 1, 1).unwrap();
        let mut r = renderer(0, 9, false);
        let mut screen = vec![0; WIDTH * HEIGHT];
        r.setup_frame(&game).unwrap();
        r.clear_planes();
        r.solid = [(-9, -1), (288, i32::MAX)]
            .map(|(first, last)| ClipRange { first, last })
            .to_vec();
        let wall = segs::WallLine {
            seg: 0,
            angle1: r.point_to_angle(0, 0),
            front: Room::from(&game.level.sectors[0]),
            back: None,
        };
        let mut add = |first, last| {
            r.clip_solid(&mut game, &mut screen, wall, first, last).unwrap();
            r.solid.iter().map(|s| (s.first, s.last)).collect::<Vec<_>>()
        };
        let (left, right) = ((-9, -1), (288, i32::MAX));
        assert_eq!(add(10, 20), [left, (10, 20), right]);
        assert_eq!(add(30, 40), [left, (10, 20), (30, 40), right]);
        assert_eq!(add(12, 18).len(), 4);
        assert_eq!(add(5, 35)[..3], [left, (5, 40), right]);
        assert_eq!(add(5, 35).len(), 4);
        // Only the parts that were visible have been drawn.
        let drawn: Vec<_> = r.drawsegs.iter().map(|d| (d.x1, d.x2)).collect();
        assert_eq!(drawn, [(10, 20), (30, 40), (5, 9), (21, 29)]);
    }

    #[test]
    fn low_detail_draws_every_column_twice() {
        let r = renderer(3, 10, true);
        let mut screen = vec![0; WIDTH * HEIGHT];
        let mut c = WallColumn {
            x: 1,
            yl: 0,
            yh: 1,
            iscale: FRACUNIT,
            texturemid: 0,
            colormap: 0,
            source: Column::new(&[], 0),
        };
        r.draw_column(&mut screen, &c).unwrap();
        assert_eq!(screen[..5], [0, 0, 3, 3, 0]);
        assert_eq!(screen.iter().filter(|&&p| p == 3).count(), 4);
        c.yh = 200;
        assert!(r.draw_column(&mut screen, &c).is_err());
    }

    #[test]
    fn a_thing_without_a_picture_ends_the_game_when_it_is_drawn() {
        let mut game = room(0, &[PLAYER]);
        let mut demo = vec![109, 2, 1, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0];
        demo.extend([0; 4 * 9]);
        game.play_demo(demo).unwrap();
        game.ticker().unwrap();
        game.ticker().unwrap();

        // Nothing has a picture here, not even the weapon.
        let mut screen = vec![0; WIDTH * HEIGHT];
        let mut renderer = renderer(0, 10, false);
        let stop = Stop::from(renderer.render_player_view(&mut game, &mut screen).unwrap_err());
        assert!(matches!(&stop, Stop::Fatal(why) if why.contains("invalid sprite frame")));
        assert_eq!(game.ending(stop), Stop::Quit);
    }
}
