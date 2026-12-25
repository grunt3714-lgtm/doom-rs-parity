//! The map that the player can look at (`am_map.c`).

use crate::{
    cheats::Typed,
    fixed::{self, Fixed, FRACBITS, FRACUNIT},
    game::Game,
    input::{keys, Event},
    items::{PW_ALLMAP, PW_INVISIBILITY},
    level::{ML_MAPPED, ML_SECRET},
    menu::cut,
    mobj::Mobj,
    strings::*,
    status::ST_HEIGHT,
    stop::Stop,
    tables::{finecosine, Angle, ANGLETOFINESHIFT, FINESINE},
    video::{self, Patch, HEIGHT, WIDTH},
};

/// `f_w` and `f_h`: the size of the map on the screen.
const F_W: i32 = WIDTH as i32;
const F_H: i32 = (HEIGHT - ST_HEIGHT) as i32;

// The colours of what is on the map.
const BACKGROUND: u8 = 0;
const REDS: u8 = 176;
const GRAYS: u8 = 96;
const BROWNS: u8 = 64;
const GREENS: u8 = 112;
const YELLOWS: u8 = 231;
const WHITE: u8 = 209;
const NEARLY_BLACK: u8 = 246;
const WALLCOLORS: u8 = REDS;
const TELEPORTERS: u8 = REDS + 8;
const FDWALLCOLORS: u8 = BROWNS;
const CDWALLCOLORS: u8 = YELLOWS;
const TSWALLCOLORS: u8 = GRAYS;
/// What the player has seen only on a map.
const UNSEENCOLORS: u8 = GRAYS + 3;
const GRIDCOLORS: u8 = GRAYS + 8;

const NUMMARKPOINTS: usize = 10;
/// The size of the buffer for the text about a new one.
const MARK_MESSAGE_SIZE: usize = 20;
/// `INITSCALEMTOF`
const INITSCALE: Fixed = 13107;
/// `F_PANINC`: how far the map moves in a tic, in pixels.
const F_PANINC: i32 = 4;
/// How fast it zooms: twice as large in a second.
const M_ZOOMIN: Fixed = 66846;
const M_ZOOMOUT: Fixed = 64250;

const PLAYERRADIUS: Fixed = 16 * FRACUNIT;
/// The side of a block, which is also that of the grid.
const BLOCK: Fixed = 128 * FRACUNIT;
/// `LINE_NEVERSEE`: `ML_DONTDRAW`
const ML_DONTDRAW: i16 = 128;

const KEY_ZOOMIN: i32 = b'=' as i32;
const KEY_ZOOMOUT: i32 = b'-' as i32;
const KEY_MAXZOOM: i32 = b'0' as i32;
const KEY_FOLLOW: i32 = b'f' as i32;
const KEY_GRID: i32 = b'g' as i32;
const KEY_MARK: i32 = b'm' as i32;
const KEY_CLEARMARK: i32 = b'c' as i32;

/// `mline_t`: from one point of the level to another.
type Line = [(Fixed, Fixed); 2];

/// The length of the arrow.
const R: Fixed = 8 * PLAYERRADIUS / 7;
const PLAYER_ARROW: [Line; 7] = [
    [(-R + R / 8, 0), (R, 0)],
    [(R, 0), (R - R / 2, R / 4)],
    [(R, 0), (R - R / 2, -R / 4)],
    [(-R + R / 8, 0), (-R - R / 8, R / 4)],
    [(-R + R / 8, 0), (-R - R / 8, -R / 4)],
    [(-R + 3 * R / 8, 0), (-R + R / 8, R / 4)],
    [(-R + 3 * R / 8, 0), (-R + R / 8, -R / 4)],
];
/// With "ddt" on it.
const CHEAT_PLAYER_ARROW: [Line; 16] = [
    [(-R + R / 8, 0), (R, 0)],
    [(R, 0), (R - R / 2, R / 6)],
    [(R, 0), (R - R / 2, -R / 6)],
    [(-R + R / 8, 0), (-R - R / 8, R / 6)],
    [(-R + R / 8, 0), (-R - R / 8, -R / 6)],
    [(-R + 3 * R / 8, 0), (-R + R / 8, R / 6)],
    [(-R + 3 * R / 8, 0), (-R + R / 8, -R / 6)],
    [(-R / 2, 0), (-R / 2, -R / 6)],
    [(-R / 2, -R / 6), (-R / 2 + R / 6, -R / 6)],
    [(-R / 2 + R / 6, -R / 6), (-R / 2 + R / 6, R / 4)],
    [(-R / 6, 0), (-R / 6, -R / 6)],
    [(-R / 6, -R / 6), (0, -R / 6)],
    [(0, -R / 6), (0, R / 4)],
    [(R / 6, R / 4), (R / 6, -R / 7)],
    [(R / 6, -R / 7), (R / 6 + R / 32, -R / 7 - R / 32)],
    [(R / 6 + R / 32, -R / 7 - R / 32), (R / 6 + R / 10, -R / 7)],
];
/// `thintriangle_guy`: a thing.
const TRIANGLE: [Line; 3] = [
    [(-32768, -45875), (FRACUNIT, 0)],
    [(FRACUNIT, 0), (-32768, 45875)],
    [(-32768, 45875), (-32768, -45875)],
];

/// The variables of `am_map.c`. Most of them outlive a level.
#[derive(Debug, Clone)]
pub struct Automap {
    /// `automapactive`
    pub active: bool,
    /// `stopped`: it can be active no more without having been stopped.
    stopped: bool,
    /// 1 shows all walls, 2 all things as well.
    cheating: u8,
    /// What has been typed of the cheat for it.
    typed: Typed,
    grid: bool,
    /// `followplayer`
    follow: bool,
    /// `bigstate`: all of the level is shown.
    big: bool,

    /// `m_paninc`: how far the map moves in a tic.
    pan: (Fixed, Fixed),
    /// `mtof_zoommul` and `ftom_zoommul`: how it zooms.
    zoom: (Fixed, Fixed),
    /// `m_x`, `m_y`, `m_w` and `m_h`: the part of the level on the screen.
    x: Fixed,
    y: Fixed,
    w: Fixed,
    h: Fixed,
    /// `m_x2`, `m_y2`
    x2: Fixed,
    y2: Fixed,
    /// The same as it was before all of the level was shown (`old_m_x`...).
    old: (Fixed, Fixed, Fixed, Fixed),
    /// `min_x`, `min_y`, `max_x` and `max_y`: the size of the level.
    min: (Fixed, Fixed),
    max: (Fixed, Fixed),
    /// `scale_mtof` and `scale_ftom`: pixels for a unit, and units for a pixel.
    scale: Fixed,
    unscale: Fixed,
    min_scale: Fixed,
    max_scale: Fixed,
    /// `f_oldloc`: where the player was when the map last moved with them.
    /// `None` is nowhere.
    followed: Option<(Fixed, Fixed)>,
    /// `markpoints` and `markpointnum`
    marks: [Option<(Fixed, Fixed)>; NUMMARKPOINTS],
    next_mark: usize,
    /// `lastlevel` and `lastepisode`: the level that all this is about.
    level: Option<(i32, i32)>,
}

impl Default for Automap {
    fn default() -> Automap {
        Automap {
            active: false,
            stopped: true,
            cheating: 0,
            typed: Typed::default(),
            grid: false,
            follow: true,
            big: false,
            pan: (0, 0),
            zoom: (FRACUNIT, FRACUNIT),
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            x2: 0,
            y2: 0,
            old: (0, 0, 0, 0),
            min: (0, 0),
            max: (0, 0),
            scale: INITSCALE,
            unscale: 0,
            min_scale: 0,
            max_scale: 0,
            followed: None,
            marks: [None; NUMMARKPOINTS],
            next_mark: 0,
            level: None,
        }
    }
}

impl Automap {
    /// `FTOM`: the length of so many pixels in the level.
    fn units(&self, pixels: i32) -> Fixed {
        fixed::mul(pixels.wrapping_shl(FRACBITS), self.unscale)
    }

    /// `MTOF`
    fn pixels(&self, units: Fixed) -> i32 {
        fixed::mul(units, self.scale) >> FRACBITS
    }

    /// `CXMTOF` and `CYMTOF`: where a point of the level is on the screen.
    fn on_screen(&self, (x, y): (Fixed, Fixed)) -> (i32, i32) {
        let row = self.pixels(y.wrapping_sub(self.y));
        (self.pixels(x.wrapping_sub(self.x)), F_H.wrapping_sub(row))
    }

    fn set_corner(&mut self, x: Fixed, y: Fixed) {
        self.x = x;
        self.y = y;
        self.x2 = x.wrapping_add(self.w);
        self.y2 = y.wrapping_add(self.h);
    }

    /// Shows what is around a point.
    fn center(&mut self, x: Fixed, y: Fixed) {
        self.set_corner(x.wrapping_sub(self.w / 2), y.wrapping_sub(self.h / 2));
    }

    fn middle(&self) -> (Fixed, Fixed) {
        (self.x.wrapping_add(self.w / 2), self.y.wrapping_add(self.h / 2))
    }

    /// `AM_activateNewScale`
    fn set_scale(&mut self, scale: Fixed) {
        self.scale = scale;
        self.unscale = fixed::div(FRACUNIT, scale);
        let (x, y) = self.middle();
        self.w = self.units(F_W);
        self.h = self.units(F_H);
        self.center(x, y);
    }

    /// `AM_changeWindowLoc`
    fn change_window_loc(&mut self) {
        if self.pan != (0, 0) {
            self.follow = false;
            self.followed = None;
        }
        self.x = self.x.wrapping_add(self.pan.0);
        self.y = self.y.wrapping_add(self.pan.1);
        // The middle stays in the level.
        let keep = |at: Fixed, half: Fixed, min: Fixed, max: Fixed| {
            let middle = at.wrapping_add(half);
            if middle > max {
                max.wrapping_sub(half)
            } else if middle < min {
                min.wrapping_sub(half)
            } else {
                at
            }
        };
        let x = keep(self.x, self.w / 2, self.min.0, self.max.0);
        let y = keep(self.y, self.h / 2, self.min.1, self.max.1);
        self.set_corner(x, y);
    }

    fn clear_marks(&mut self) {
        self.marks = [None; NUMMARKPOINTS];
        self.next_mark = 0;
    }
}

/// Two scales of which the smaller one shows all of the level.
fn scale_for(pixels: i32, units: Fixed) -> Fixed {
    fixed::div(pixels << FRACBITS, units)
}

impl Game {
    fn player_position(&self) -> (Fixed, Fixed) {
        let mo = &self.thinkers[self.player_mo()];
        (mo.x, mo.y)
    }

    /// `AM_LevelInit`: the map of another level.
    fn init_automap_level(&mut self) {
        let map = &mut self.automap;
        map.clear_marks();
        // `AM_findMinMaxBoundaries`. A point that moves one end is not looked
        // at for the other.
        let (mut min, mut max) = ((i32::MAX, i32::MAX), (-i32::MAX, -i32::MAX));
        let stretch = |at: Fixed, min: &mut Fixed, max: &mut Fixed| {
            if at < *min {
                *min = at;
            } else if at > *max {
                *max = at;
            }
        };
        for v in &self.level.vertexes {
            stretch(v.x, &mut min.0, &mut max.0);
            stretch(v.y, &mut min.1, &mut max.1);
        }
        (map.min, map.max) = (min, max);
        let across = scale_for(F_W, max.0.wrapping_sub(min.0));
        let down = scale_for(F_H, max.1.wrapping_sub(min.1));
        map.min_scale = across.min(down);
        map.max_scale = scale_for(F_H, 2 * PLAYERRADIUS);

        // 0.7
        map.scale = fixed::div(map.min_scale, 45875);
        if map.scale > map.max_scale {
            map.scale = map.min_scale;
        }
        map.unscale = fixed::div(FRACUNIT, map.scale);
    }

    /// `AM_Stop`. The message to the status bar counts there as a key that is
    /// part of no cheat.
    pub(crate) fn stop_automap(&mut self) -> Result<(), Stop> {
        self.automap.active = false;
        self.automap.stopped = true;
        self.cheat_responder(0)
    }

    /// `AM_Start`
    fn start_automap(&mut self) -> Result<(), Stop> {
        if !self.automap.stopped {
            self.stop_automap()?;
        }
        self.automap.stopped = false;
        let level = Some((self.map, self.episode));
        if self.automap.level != level {
            self.init_automap_level();
            self.automap.level = level;
        }

        // `AM_initVariables`
        let (x, y) = self.player_position();
        let map = &mut self.automap;
        map.active = true;
        map.followed = None;
        map.pan = (0, 0);
        map.zoom = (FRACUNIT, FRACUNIT);
        map.w = map.units(F_W);
        map.h = map.units(F_H);
        map.center(x, y);
        map.change_window_loc();
        map.old = (map.x, map.y, map.w, map.h);
        self.status.redraw();
        Ok(())
    }

    /// `AM_Responder`: whether the map took the event.
    pub(crate) fn automap_responder(&mut self, event: Event) -> Result<bool, Stop> {
        let Event::Key { code, down } = event else {
            return Ok(false);
        };
        if !self.automap.active {
            if down && code == keys::TAB {
                self.start_automap()?;
                self.view_active = false;
                return Ok(true);
            }
            return Ok(false);
        }
        let map = &mut self.automap;
        if !down {
            match code {
                keys::RIGHTARROW | keys::LEFTARROW if !map.follow => map.pan.0 = 0,
                keys::UPARROW | keys::DOWNARROW if !map.follow => map.pan.1 = 0,
                KEY_ZOOMIN | KEY_ZOOMOUT => map.zoom = (FRACUNIT, FRACUNIT),
                _ => {}
            }
            return Ok(false);
        }

        let mut taken = true;
        let pan = map.units(F_PANINC);
        match code {
            keys::RIGHTARROW if !map.follow => map.pan.0 = pan,
            keys::LEFTARROW if !map.follow => map.pan.0 = -pan,
            keys::UPARROW if !map.follow => map.pan.1 = pan,
            keys::DOWNARROW if !map.follow => map.pan.1 = -pan,
            KEY_ZOOMOUT => map.zoom = (M_ZOOMOUT, M_ZOOMIN),
            KEY_ZOOMIN => map.zoom = (M_ZOOMIN, M_ZOOMOUT),
            keys::TAB => {
                map.big = false;
                self.view_active = true;
                self.stop_automap()?;
            }
            KEY_MAXZOOM => self.toggle_big(),
            KEY_FOLLOW => {
                map.follow = !map.follow;
                map.followed = None;
                let on = map.follow;
                self.tell(if on { AMSTR_FOLLOWON } else { AMSTR_FOLLOWOFF });
            }
            KEY_GRID => {
                map.grid = !map.grid;
                let on = map.grid;
                self.tell(if on { AMSTR_GRIDON } else { AMSTR_GRIDOFF });
            }
            KEY_MARK => {
                let number = map.next_mark;
                map.marks[number] = Some(map.middle());
                map.next_mark = (number + 1) % NUMMARKPOINTS;
                let text = format!("{} {number}", self.defs.strings.get(AMSTR_MARKEDSPOT));
                self.players[self.shown].message = Some(cut(text, MARK_MESSAGE_SIZE));
            }
            KEY_CLEARMARK => {
                map.clear_marks();
                self.tell(AMSTR_MARKSCLEARED);
            }
            _ => taken = false,
        }
        if self.automap.typed.check(&self.defs.cheats.amap, code as u8) {
            taken = false;
            self.automap.cheating = (self.automap.cheating + 1) % 3;
        }
        Ok(taken)
    }

    /// All of the level, or what was shown before.
    fn toggle_big(&mut self) {
        let player = self.player_position();
        let map = &mut self.automap;
        map.big = !map.big;
        if map.big {
            map.old = (map.x, map.y, map.w, map.h);
            map.set_scale(map.min_scale);
            return;
        }
        // `AM_restoreScaleAndLoc`
        let (x, y, w, h) = map.old;
        (map.w, map.h) = (w, h);
        if map.follow {
            map.center(player.0, player.1);
        } else {
            map.set_corner(x, y);
        }
        map.scale = scale_for(F_W, map.w);
        map.unscale = fixed::div(FRACUNIT, map.scale);
    }

    /// `AM_Ticker`
    pub(crate) fn automap_ticker(&mut self) {
        if !self.automap.active {
            return;
        }
        let player = self.player_position();
        let map = &mut self.automap;
        if map.follow && map.followed != Some(player) {
            // To a whole pixel.
            let whole = |at: Fixed| map.units(map.pixels(at));
            let (x, y) = (whole(player.0), whole(player.1));
            map.center(x, y);
            map.followed = Some(player);
        }
        if map.zoom.1 != FRACUNIT {
            // `AM_changeWindowScale`
            let scale = fixed::mul(map.scale, map.zoom.0);
            map.set_scale(if scale < map.min_scale {
                map.min_scale
            } else {
                scale.min(map.max_scale)
            });
        }
        if map.pan != (0, 0) {
            map.change_window_loc();
        }
    }
}

/// `DOOUTCODE`: on which sides of the screen a point is.
fn outside((x, y): (i32, i32)) -> u8 {
    let up_down = match y {
        _ if y < 0 => TOP,
        _ if y >= F_H => BOTTOM,
        _ => 0,
    };
    up_down
        | match x {
            _ if x < 0 => LEFT,
            _ if x >= F_W => RIGHT,
            _ => 0,
        }
}

const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const BOTTOM: u8 = 4;
const TOP: u8 = 8;

/// Draws the map.
struct Drawer<'a> {
    game: &'a Game,
    map: &'a Automap,
    screen: &'a mut [u8],
}

/// `AM_Drawer`
pub(crate) fn draw(game: &Game, screen: &mut [u8]) -> Result<(), String> {
    let map = &game.automap;
    screen[..(F_W * F_H) as usize].fill(BACKGROUND);
    let mut drawer = Drawer { game, map, screen };
    if map.grid {
        drawer.grid();
    }
    drawer.walls();
    drawer.players();
    if map.cheating == 2 {
        drawer.things();
    }
    // `AM_drawCrosshair`
    drawer.screen[(F_W * (F_H + 1) / 2) as usize] = GRAYS;
    drawer.marks()
}

impl Drawer<'_> {
    /// `AM_drawPlayers`: with others, each has another colour.
    fn players(&mut self) {
        let game = self.game;
        let thing = |who: usize| game.players[who].mo.and_then(|id| game.thinkers.mobj(id));
        if !game.netgame {
            let arrow: &[Line] =
                if self.map.cheating != 0 { &CHEAT_PLAYER_ARROW } else { &PLAYER_ARROW };
            if let Some(mo) = thing(game.shown) {
                self.character(arrow, None, mo, WHITE);
            }
            return;
        }
        for (who, color) in [GREENS, GRAYS, BROWNS, REDS].into_iter().enumerate() {
            let hidden = game.players[who].powers[PW_INVISIBILITY] != 0;
            if let Some(mo) = thing(who).filter(|_| game.in_game[who]) {
                self.character(&PLAYER_ARROW, None, mo, if hidden { NEARLY_BLACK } else { color });
            }
        }
    }

    /// `AM_drawMline`
    fn line(&mut self, line: Line, color: u8) {
        if let Some([a, b]) = self.clip(line) {
            self.pixels(a, b, color);
        }
    }

    /// `AM_clipMline`: the part of a line that is on the screen, in pixels.
    fn clip(&self, line: Line) -> Option<[(i32, i32); 2]> {
        let map = self.map;
        let mut codes = line.map(|(x, y)| {
            let up_down = match y {
                _ if y > map.y2 => TOP,
                _ if y < map.y => BOTTOM,
                _ => 0,
            };
            up_down
                | match x {
                    _ if x < map.x => LEFT,
                    _ if x > map.x2 => RIGHT,
                    _ => 0,
                }
        });
        if codes[0] & codes[1] != 0 {
            return None;
        }
        let mut ends = line.map(|p| map.on_screen(p));
        codes = ends.map(outside);
        while codes[0] | codes[1] != 0 {
            if codes[0] & codes[1] != 0 {
                return None;
            }
            // An end that is outside moves to the edge of the screen.
            let end = usize::from(codes[0] == 0);
            let [(ax, ay), (bx, by)] = ends;
            let (dx, dy) = (bx.wrapping_sub(ax), by.wrapping_sub(ay));
            let part = |a: i32, by: i32, of: i32| a.wrapping_mul(by).wrapping_div(of);
            let code = codes[end];
            ends[end] = if code & TOP != 0 {
                (ax.wrapping_add(part(dx, ay, dy.wrapping_neg())), 0)
            } else if code & BOTTOM != 0 {
                (ax.wrapping_add(part(dx, ay.wrapping_sub(F_H), dy.wrapping_neg())), F_H - 1)
            } else if code & RIGHT != 0 {
                (F_W - 1, ay.wrapping_add(part(dy, (F_W - 1).wrapping_sub(ax), dx)))
            } else {
                (0, ay.wrapping_add(part(dy, ax.wrapping_neg(), dx)))
            };
            codes[end] = outside(ends[end]);
        }
        Some(ends)
    }

    /// `AM_drawFline`: a line of pixels (Bresenham).
    fn pixels(&mut self, (mut x, mut y): (i32, i32), (bx, by): (i32, i32), color: u8) {
        let (dx, dy) = (bx - x, by - y);
        let (ax, ay) = (2 * dx.abs(), 2 * dy.abs());
        let sign = |n: i32| if n < 0 { -1 } else { 1 };
        let (sx, sy) = (sign(dx), sign(dy));
        let mut d = if ax > ay { ay - ax / 2 } else { ax - ay / 2 };
        loop {
            self.screen[(y * F_W + x) as usize] = color;
            if ax > ay {
                if x == bx {
                    return;
                }
                if d >= 0 {
                    y += sy;
                    d -= ax;
                }
                x += sx;
                d += ay;
            } else {
                if y == by {
                    return;
                }
                if d >= 0 {
                    x += sx;
                    d -= ay;
                }
                y += sy;
                d += ax;
            }
        }
    }

    /// `AM_drawGrid`: the blocks of the level.
    fn grid(&mut self) {
        let map = self.map;
        // The first line, and then one after another up to the end.
        let steps = |start: Fixed, origin: Fixed, length: Fixed| {
            let past = start.wrapping_sub(origin) % BLOCK;
            let first = if past != 0 { start.wrapping_add(BLOCK - past) } else { start };
            let end = start.wrapping_add(length);
            std::iter::successors(Some(first), |at| at.checked_add(BLOCK))
                .take_while(move |&at| at < end)
        };
        let blocks = &self.game.level.blockmap;
        for x in steps(map.x, blocks.orgx, map.w) {
            self.line([(x, map.y), (x, map.y.wrapping_add(map.h))], GRIDCOLORS);
        }
        for y in steps(map.y, blocks.orgy, map.h) {
            self.line([(map.x, y), (map.x.wrapping_add(map.w), y)], GRIDCOLORS);
        }
    }

    /// `AM_drawWalls`
    fn walls(&mut self) {
        let level = &self.game.level;
        let cheating = self.map.cheating != 0;
        for l in &level.lines {
            let hidden = l.flags & ML_DONTDRAW != 0 && !cheating;
            if hidden {
                continue;
            }
            let color = if cheating || l.flags & ML_MAPPED != 0 {
                let rooms = l.backsector.and_then(|back| {
                    Some((level.sectors.get(l.frontsector)?, level.sectors.get(back)?))
                });
                match rooms {
                    None => WALLCOLORS,
                    Some(_) if l.special == 39 => TELEPORTERS,
                    // A secret door looks like a wall.
                    Some(_) if l.flags & ML_SECRET != 0 => WALLCOLORS,
                    Some((f, b)) if f.floorheight != b.floorheight => FDWALLCOLORS,
                    Some((f, b)) if f.ceilingheight != b.ceilingheight => CDWALLCOLORS,
                    Some(_) if cheating => TSWALLCOLORS,
                    Some(_) => continue,
                }
            } else if self.game.players[self.game.shown].powers[PW_ALLMAP] != 0 {
                UNSEENCOLORS
            } else {
                continue;
            };
            let ends = [l.v1, l.v2].map(|v| (level.vertexes[v].x, level.vertexes[v].y));
            self.line(ends, color);
        }
    }

    /// `AM_drawLineCharacter`: a picture made of lines, where a thing is.
    fn character(&mut self, lines: &[Line], scale: Option<Fixed>, at: &Mobj, color: u8) {
        for line in lines {
            let line = line.map(|(mut x, mut y)| {
                if let Some(scale) = scale {
                    (x, y) = (fixed::mul(scale, x), fixed::mul(scale, y));
                }
                if at.angle != 0 {
                    (x, y) = rotate(x, y, at.angle);
                }
                (x.wrapping_add(at.x), y.wrapping_add(at.y))
            });
            self.line(line, color);
        }
    }

    /// `AM_drawThings`
    fn things(&mut self) {
        let game = self.game;
        for sector in &game.level.sectors {
            let mut next = sector.thinglist;
            while let Some(id) = next {
                let mobj = &game.thinkers[id];
                self.character(&TRIANGLE, Some(16 << FRACBITS), mobj, GREENS);
                next = mobj.snext;
            }
        }
    }

    /// `AM_drawMarks`
    fn marks(&mut self) -> Result<(), String> {
        for (i, mark) in self.map.marks.iter().enumerate() {
            // Such a place counts as none.
            let Some(point) = mark.filter(|&(x, _)| x != -1) else {
                continue;
            };
            let (x, y) = self.map.on_screen(point);
            // The size of a number, more or less.
            if (0..=F_W - 5).contains(&x) && (0..=F_H - 6).contains(&y) {
                let number = self.game.wad.lump_by_name(&format!("AMMNUM{i}"))?;
                video::draw_patch(self.screen, x, y, Patch::new(number))?;
            }
        }
        Ok(())
    }
}

/// `AM_rotate`
fn rotate(x: Fixed, y: Fixed, angle: Angle) -> (Fixed, Fixed) {
    let fine = (angle >> ANGLETOFINESHIFT) as usize;
    let (sine, cosine) = (FINESINE[fine], finecosine(fine));
    (
        fixed::mul(x, cosine).wrapping_sub(fixed::mul(y, sine)),
        fixed::mul(x, sine).wrapping_add(fixed::mul(y, cosine)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    fn press(g: &mut Game, code: i32) -> bool {
        g.automap_responder(Event::Key { code, down: true }).unwrap()
    }

    fn open() -> Game {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        assert!(press(&mut g, keys::TAB));
        g
    }

    #[test]
    fn walls_are_on_the_map_when_they_have_been_seen() {
        let mut g = open();
        let mut screen = vec![7; WIDTH * HEIGHT];
        let count = |screen: &[u8], c| screen.iter().filter(|&&p| p == c).count();
        draw(&g, &mut screen).unwrap();
        assert_eq!((count(&screen, WALLCOLORS), count(&screen, 7)), (0, WIDTH * ST_HEIGHT));
        assert!(count(&screen, WHITE) > 5);
        assert_eq!(screen[WIDTH * 84 + 160], GRAYS);
        g.level.lines[0].flags |= ML_MAPPED;
        press(&mut g, KEY_MAXZOOM);
        draw(&g, &mut screen).unwrap();
        let one = count(&screen, WALLCOLORS);
        assert!(one > 100);
        for key in *b"iddt" {
            press(&mut g, key.into());
        }
        draw(&g, &mut screen).unwrap();
        assert!(count(&screen, WALLCOLORS) > 3 * one);
    }

    #[test]
    fn the_map_follows_the_player_or_the_keys() {
        let mut g = open();
        assert!(!press(&mut g, keys::RIGHTARROW), "it is for the player");
        g.automap_ticker();
        let x = g.automap.x;
        press(&mut g, KEY_FOLLOW);
        assert_eq!(g.players[g.who].message.as_deref(), Some(AMSTR_FOLLOWOFF));
        assert!(press(&mut g, keys::RIGHTARROW));
        g.automap_ticker();
        assert_eq!(g.automap.x - x, g.automap.units(4));
        g.automap_responder(Event::Key { code: keys::RIGHTARROW, down: false }).unwrap();
        g.automap_ticker();
        assert_eq!(g.automap.x - x, g.automap.units(4));

        // The middle does not leave the level.
        press(&mut g, keys::LEFTARROW);
        (0..500).for_each(|_| g.automap_ticker());
        assert_eq!(g.automap.middle().0, 0);
    }

    #[test]
    fn lines_end_at_the_edge() {
        let g = open();
        let mut screen = vec![0; WIDTH * HEIGHT];
        let map = &g.automap;
        let drawer = Drawer { game: &g, map, screen: &mut screen };
        let (cx, cy) = map.middle();
        let far = 4000 * FRACUNIT;
        let ends = drawer.clip([(cx - far, cy), (cx + far, cy)]).unwrap();
        assert_eq!((ends[0].0, ends[1].0), (0, F_W - 1));
        assert_eq!(drawer.clip([(cx - far, cy - far), (cx + far, cy - far)]), None);
    }
}
