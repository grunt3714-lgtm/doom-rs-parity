//! How things move and what stops them (`p_map.c`): positions, steps, sliding
//! along walls, using lines, and what a moving floor or ceiling does to the
//! things in its sector. Attacks are in `attack`.

use crate::{
    fixed::{self, approx_distance, Fixed, FRACUNIT},
    game::Game,
    info::*,
    level::{
        SlopeType, BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP, MAPBLOCKSHIFT, MAXRADIUS, ML_BLOCKING,
        ML_BLOCKMONSTERS, ML_TWOSIDED,
    },
    maputl::Intercept,
    sounds::SFX_NOWAY,
    stop::Stop,
    tables::{finecosine, point_to_angle2, ANG180, ANGLETOFINESHIFT, FINESINE},
    thinker::ThinkerId,
    sound::SoundOrigin,
};

/// The highest step that a thing can take.
const MAXSTEP: Fixed = 24 * FRACUNIT;

/// `USERANGE`: how far a player reaches, in whole units.
const USERANGE: i32 = 64;

/// `MAXSPECIALCROSS_ORIGINAL`: more special lines at a time wrote over other
/// variables in DOOM.
const MAXSPECIALCROSS: usize = 8;

/// `DEFAULT_SPECHIT_MAGIC` and the size of a line in DOOM: the address of a
/// line was the first plus so much for each line before it.
const SPECHIT_MAGIC: u32 = 0x01c0_9c98;
const LINE_SIZE: u32 = 0x3e;

/// The variables of `p_map.c` for the move that is being tried. They keep
/// their values between moves, and one that a line sets off in the middle of
/// another changes them for both.
#[derive(Debug, Clone, Default)]
pub struct Move {
    /// `tmthing`: what wants to go there.
    pub thing: Option<ThinkerId>,
    /// `tmx` and `tmy`: where the thing wants to go.
    pub x: Fixed,
    pub y: Fixed,
    /// `tmbbox`: the space it takes there.
    pub bbox: [Fixed; 4],
    /// `floatok`: it would fit, if it were at the right height.
    pub floatok: bool,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    /// `tmdropoffz`: the lowest floor below it.
    pub dropoffz: Fixed,
    /// `spechit`: the special lines that it touches.
    pub spechit: Vec<usize>,
    /// `crushchange`: whether what does not fit is hurt. Like the next one it
    /// is a number, since 1 is not the only one that is not 0.
    pub crushchange: i32,
    /// `nofit`: whether something does not fit.
    pub nofit: i32,
}

impl Game {
    /// The start of `P_CheckPosition` and `P_TeleportMove`: takes the heights
    /// of the place itself.
    fn start_move(&mut self, thing: ThinkerId, x: Fixed, y: Fixed) {
        let radius = self.thinkers[thing].radius;
        let subsector = self.level.point_in_subsector(x, y);
        let sector = &self.level.sectors[self.level.subsectors[subsector].sector];
        let mv = &mut self.mv;
        mv.thing = Some(thing);
        (mv.x, mv.y) = (x, y);
        mv.bbox[BOXTOP] = y.wrapping_add(radius);
        mv.bbox[BOXBOTTOM] = y.wrapping_sub(radius);
        mv.bbox[BOXRIGHT] = x.wrapping_add(radius);
        mv.bbox[BOXLEFT] = x.wrapping_sub(radius);
        mv.floorz = sector.floorheight;
        mv.dropoffz = sector.floorheight;
        mv.ceilingz = sector.ceilingheight;
        mv.spechit.clear();
        self.ceilingline = None;
        self.validcount = self.validcount.wrapping_add(1);
    }

    /// The blocks that the moving thing touches, column by column. Things can
    /// reach into a block from `margin` outside of it.
    fn blocks_of_move(&self, margin: Fixed) -> impl Iterator<Item = (i32, i32)> {
        let map = &self.level.blockmap;
        let block = |edge: Fixed, origin: Fixed, margin: Fixed| {
            edge.wrapping_sub(origin).wrapping_add(margin) >> MAPBLOCKSHIFT
        };
        let bbox = &self.mv.bbox;
        let (left, right) = (bbox[BOXLEFT], bbox[BOXRIGHT]);
        let (bottom, top) = (bbox[BOXBOTTOM], bbox[BOXTOP]);
        let columns = block(left, map.orgx, -margin)..=block(right, map.orgx, margin);
        let rows = block(bottom, map.orgy, -margin)..=block(top, map.orgy, margin);
        columns.flat_map(move |x| rows.clone().map(move |y| (x, y)))
    }

    /// Whether the moving thing would touch `other`.
    fn meets(&self, thing: ThinkerId, other: ThinkerId) -> bool {
        let o = &self.thinkers[other];
        let dist = o.radius.wrapping_add(self.thinkers[thing].radius);
        o.x.wrapping_sub(self.mv.x).wrapping_abs() < dist
            && o.y.wrapping_sub(self.mv.y).wrapping_abs() < dist
            && other != thing
    }

    /// `PIT_StompThing`: what stands where another thing appears is killed.
    fn stomp(&mut self, thing: ThinkerId, other: ThinkerId) -> Result<bool, Stop> {
        if self.thinkers[other].flags & MF_SHOOTABLE == 0 || !self.meets(thing, other) {
            return Ok(true);
        }
        // Monsters do so in the last level of DOOM II only.
        if self.thinkers[thing].player.is_none() && self.map != 30 {
            return Ok(false);
        }
        self.damage_mobj(other, Some(thing), Some(thing), 10000)?;
        Ok(true)
    }

    /// `P_TeleportMove`: puts a thing somewhere else, if it can.
    pub(crate) fn teleport_move(
        &mut self,
        thing: ThinkerId,
        x: Fixed,
        y: Fixed,
    ) -> Result<bool, Stop> {
        self.start_move(thing, x, y);
        for (bx, by) in self.blocks_of_move(MAXRADIUS) {
            if !self.each_thing_in_block(bx, by, |game, other| game.stomp(thing, other))? {
                return Ok(false);
            }
        }
        self.finish_move(thing, x, y);
        Ok(true)
    }

    /// Puts a thing where `mv` found the heights.
    fn finish_move(&mut self, thing: ThinkerId, x: Fixed, y: Fixed) {
        self.unset_thing_position(thing);
        let mobj = &mut self.thinkers[thing];
        mobj.floorz = self.mv.floorz;
        mobj.ceilingz = self.mv.ceilingz;
        mobj.x = x;
        mobj.y = y;
        self.set_thing_position(thing);
    }

    /// `PIT_CheckLine`: whether the line lets the moving thing through. Takes
    /// the heights of the opening, and remembers special lines.
    fn check_line(&mut self, thing: ThinkerId, line: usize) -> bool {
        let ld = self.level.lines[line];
        let bbox = &self.mv.bbox;
        if bbox[BOXRIGHT] <= ld.bbox[BOXLEFT]
            || bbox[BOXLEFT] >= ld.bbox[BOXRIGHT]
            || bbox[BOXTOP] <= ld.bbox[BOXBOTTOM]
            || bbox[BOXBOTTOM] >= ld.bbox[BOXTOP]
            || self.level.box_on_line_side(bbox, &ld).is_some()
        {
            return true;
        }
        if ld.backsector.is_none() {
            return false;
        }
        let mobj = &self.thinkers[thing];
        if mobj.flags & MF_MISSILE == 0
            && (ld.flags & ML_BLOCKING != 0
                || (mobj.player.is_none() && ld.flags & ML_BLOCKMONSTERS != 0))
        {
            return false;
        }

        let opening = self.line_opening(line);
        let mv = &mut self.mv;
        if opening.top < mv.ceilingz {
            mv.ceilingz = opening.top;
            self.ceilingline = Some(line);
        }
        mv.floorz = mv.floorz.max(opening.bottom);
        mv.dropoffz = mv.dropoffz.min(opening.lowfloor);
        if ld.special != 0 {
            mv.spechit.push(line);
            mv.spechit_overrun(line);
        }
        true
    }

    /// `PIT_CheckThing`: whether another thing lets the moving one through.
    fn check_thing(&mut self, thing: ThinkerId, other: ThinkerId) -> Result<bool, Stop> {
        let o = &self.thinkers[other];
        let (flags, kind) = (o.flags, o.kind);
        if flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 || !self.meets(thing, other) {
            return Ok(true);
        }
        let mobj = &self.thinkers[thing];
        let damage = self.defs.mobjinfo[mobj.kind].damage;

        // A flying skull hits it.
        if mobj.flags & MF_SKULLFLY != 0 {
            let damage = (self.random.p_random() % 8 + 1).wrapping_mul(damage);
            self.damage_mobj(other, Some(thing), Some(thing), damage)?;
            // A monster that wakes up from this moves at once. Then it is the
            // one that stops here, and the skull does so in the next tic.
            let stopped = self.mv.thing.unwrap_or(thing);
            let mobj = &mut self.thinkers[stopped];
            mobj.flags &= !MF_SKULLFLY;
            (mobj.momx, mobj.momy, mobj.momz) = (0, 0, 0);
            let spawnstate = self.defs.mobjinfo[mobj.kind].spawnstate;
            self.set_mobj_state(stopped, spawnstate)?;
            return Ok(false);
        }

        if mobj.flags & MF_MISSILE != 0 {
            // Above or below it.
            if mobj.z > o.z.wrapping_add(o.height) || mobj.z.wrapping_add(mobj.height) < o.z {
                return Ok(true);
            }
            let shooter = mobj.target;
            if let Some(from) = shooter.map(|t| &self.thinkers[t]) {
                let nobles = [MT_KNIGHT, MT_BRUISER];
                let same = from.kind == kind
                    || (nobles.contains(&from.kind) && nobles.contains(&kind));
                if same {
                    if shooter == Some(other) {
                        return Ok(true);
                    }
                    // It explodes, but does not hurt its own kind.
                    if kind != MT_PLAYER && !self.defs.misc.species_infighting {
                        return Ok(false);
                    }
                }
            }
            if flags & MF_SHOOTABLE == 0 {
                return Ok(flags & MF_SOLID == 0);
            }
            let damage = (self.random.p_random() % 8 + 1).wrapping_mul(damage);
            self.damage_mobj(other, Some(thing), shooter, damage)?;
            return Ok(false);
        }

        if flags & MF_SPECIAL != 0 && mobj.flags & MF_PICKUP != 0 {
            // This can remove the other thing.
            self.touch_special_thing(other, thing)?;
        }
        Ok(flags & MF_SOLID == 0)
    }

    /// `P_CheckPosition`: whether a thing could be at a place, as far as walls
    /// and other things go. Leaves the heights there in `mv`. The thing picks
    /// up what it touches, even if it does not get there.
    pub(crate) fn check_position(
        &mut self,
        thing: ThinkerId,
        x: Fixed,
        y: Fixed,
    ) -> Result<bool, Stop> {
        self.start_move(thing, x, y);
        if self.thinkers[thing].flags & MF_NOCLIP != 0 {
            return Ok(true);
        }
        for (bx, by) in self.blocks_of_move(MAXRADIUS) {
            if !self.each_thing_in_block(bx, by, |game, other| game.check_thing(thing, other))? {
                return Ok(false);
            }
        }
        for (bx, by) in self.blocks_of_move(0) {
            if !self.each_line_in_block(bx, by, |game, line| game.check_line(thing, line)) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// `P_TryMove`: moves a thing, if it can go there, and sets off the lines
    /// that it crosses.
    pub(crate) fn try_move(
        &mut self,
        thing: ThinkerId,
        x: Fixed,
        y: Fixed,
    ) -> Result<bool, Stop> {
        self.mv.floatok = false;
        if !self.check_position(thing, x, y)? {
            return Ok(false);
        }
        let mobj = &self.thinkers[thing];
        let mv = &mut self.mv;
        if mobj.flags & MF_NOCLIP == 0 {
            if mv.ceilingz.wrapping_sub(mv.floorz) < mobj.height {
                return Ok(false);
            }
            mv.floatok = true;
            if mobj.flags & MF_TELEPORT == 0
                && (mv.ceilingz.wrapping_sub(mobj.z) < mobj.height
                    || mv.floorz.wrapping_sub(mobj.z) > MAXSTEP)
            {
                return Ok(false);
            }
            // Most do not go where they could fall.
            if mobj.flags & (MF_DROPOFF | MF_FLOAT) == 0
                && mv.floorz.wrapping_sub(mv.dropoffz) > MAXSTEP
            {
                return Ok(false);
            }
        }

        let (oldx, oldy) = (mobj.x, mobj.y);
        self.finish_move(thing, x, y);

        if self.thinkers[thing].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            // Last one first. A teleporter empties the list.
            while let Some(line) = self.mv.spechit.pop() {
                let (mobj, ld) = (&self.thinkers[thing], &self.level.lines[line]);
                let side = self.level.point_on_line_side(mobj.x, mobj.y, ld);
                let oldside = self.level.point_on_line_side(oldx, oldy, ld);
                if side != oldside && ld.special != 0 {
                    self.cross_special_line(line, oldside, thing)?;
                }
            }
        }
        Ok(true)
    }

    /// `P_ThingHeightClip`: puts a thing on the floor or below the ceiling
    /// after one of them moved. Whether it still fits.
    fn thing_height_clip(&mut self, thing: ThinkerId) -> Result<bool, Stop> {
        let mobj = &self.thinkers[thing];
        let (x, y, onfloor) = (mobj.x, mobj.y, mobj.z == mobj.floorz);
        // What about a high step?
        self.check_position(thing, x, y)?;
        let mobj = &mut self.thinkers[thing];
        mobj.floorz = self.mv.floorz;
        mobj.ceilingz = self.mv.ceilingz;
        if onfloor {
            mobj.z = mobj.floorz;
        } else if mobj.z.wrapping_add(mobj.height) > mobj.ceilingz {
            // One in the air is moved only if it has to be.
            mobj.z = mobj.ceilingz.wrapping_sub(mobj.height);
        }
        Ok(mobj.ceilingz.wrapping_sub(mobj.floorz) >= mobj.height)
    }

    /// `P_HitSlideLine`: what is left of a move when it goes along a wall.
    fn hit_slide_line(&self, mo: ThinkerId, line: usize, movex: Fixed, movey: Fixed) -> [Fixed; 2] {
        let ld = &self.level.lines[line];
        match ld.slopetype {
            SlopeType::Horizontal => return [movex, 0],
            SlopeType::Vertical => return [0, movey],
            SlopeType::Positive | SlopeType::Negative => {}
        }
        let mo = &self.thinkers[mo];
        let mut lineangle = point_to_angle2(0, 0, ld.dx, ld.dy);
        if self.level.point_on_line_side(mo.x, mo.y, ld) == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let mut deltaangle = point_to_angle2(0, 0, movex, movey).wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let lineangle = (lineangle >> ANGLETOFINESHIFT) as usize;
        let deltaangle = (deltaangle >> ANGLETOFINESHIFT) as usize;
        let len = fixed::mul(approx_distance(movex, movey), finecosine(deltaangle));
        [finecosine(lineangle), FINESINE[lineangle]].map(|part| fixed::mul(len, part))
    }

    /// `PTR_SlideTraverse`: whether a line lets the sliding thing through.
    fn slide_passes(&mut self, mo: ThinkerId, line: usize) -> bool {
        let ld = &self.level.lines[line];
        if ld.flags & ML_TWOSIDED == 0 {
            // It cannot be hit from behind.
            let mo = &self.thinkers[mo];
            return self.level.point_on_line_side(mo.x, mo.y, ld) == 1;
        }
        let opening = self.line_opening(line);
        let mo = &self.thinkers[mo];
        opening.range >= mo.height
            && opening.top.wrapping_sub(mo.z) >= mo.height
            && opening.bottom.wrapping_sub(mo.z) <= MAXSTEP
    }

    /// `P_SlideMove`: the player ran into something, and goes along it as far
    /// as possible.
    pub(crate) fn slide_move(&mut self, id: ThinkerId) -> Result<(), Stop> {
        for _ in 0..2 {
            let mo = &self.thinkers[id];
            let (momx, momy, radius) = (mo.momx, mo.momy, mo.radius);
            // Three corners of the thing go ahead.
            let corners = |at: Fixed, mom: Fixed| {
                let ahead = if mom > 0 { radius } else { radius.wrapping_neg() };
                (at.wrapping_add(ahead), at.wrapping_sub(ahead))
            };
            let (leadx, trailx) = corners(mo.x, momx);
            let (leady, traily) = corners(mo.y, momy);

            // `bestslidefrac` and `bestslideline`: the nearest wall.
            let mut best: Option<Intercept> = None;
            for (x, y) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                let end = (x.wrapping_add(momx), y.wrapping_add(momy));
                self.traverse_lines((x, y), end, |game, hit| {
                    let passes = game.slide_passes(id, hit.line);
                    if !passes && best.is_none_or(|b| hit.frac < b.frac) {
                        best = Some(*hit);
                    }
                    Ok(passes)
                })?;
            }
            // It must have been a thing, or a corner between the others.
            let Some(wall) = best else {
                break;
            };

            // Go up to the wall, but not quite.
            let frac = wall.frac - 0x800;
            if frac > 0 && !self.try_step(id, fixed::mul(momx, frac), fixed::mul(momy, frac))? {
                break;
            }
            let rest = (FRACUNIT - wall.frac).min(FRACUNIT);
            if rest <= 0 {
                return Ok(());
            }
            // A teleporter on the way has stopped the thing.
            let mo = &self.thinkers[id];
            let (movex, movey) = (fixed::mul(mo.momx, rest), fixed::mul(mo.momy, rest));
            let [movex, movey] = self.hit_slide_line(id, wall.line, movex, movey);
            let mo = &mut self.thinkers[id];
            (mo.momx, mo.momy) = (movex, movey);
            if self.try_step(id, movex, movey)? {
                return Ok(());
            }
        }

        // `stairstep`: one direction at a time.
        let momy = self.thinkers[id].momy;
        if !self.try_step(id, 0, momy)? {
            let momx = self.thinkers[id].momx;
            self.try_step(id, momx, 0)?;
        }
        Ok(())
    }

    /// `P_TryMove` from where the thing is.
    fn try_step(&mut self, id: ThinkerId, dx: Fixed, dy: Fixed) -> Result<bool, Stop> {
        let mo = &self.thinkers[id];
        self.try_move(id, mo.x.wrapping_add(dx), mo.y.wrapping_add(dy))
    }

    /// `P_UseLines`: the player uses the nearest special line ahead that no
    /// wall hides.
    pub(crate) fn use_lines(&mut self) -> Result<(), Stop> {
        let id = self.player_mo();
        let mo = &self.thinkers[id];
        let angle = (mo.angle >> ANGLETOFINESHIFT) as usize;
        let start = (mo.x, mo.y);
        let end = (
            mo.x.wrapping_add(finecosine(angle).wrapping_mul(USERANGE)),
            mo.y.wrapping_add(FINESINE[angle].wrapping_mul(USERANGE)),
        );
        // `PTR_UseTraverse`
        self.traverse_lines(start, end, |game, hit| {
            let ld = game.level.lines[hit.line];
            if ld.special == 0 {
                let open = game.line_opening(hit.line).range > 0;
                if !open {
                    game.start_sound(SoundOrigin::Thing(id), SFX_NOWAY);
                }
                return Ok(open);
            }
            let mo = &game.thinkers[id];
            let side = game.level.point_on_line_side(mo.x, mo.y, &ld);
            game.use_special_line(id, hit.line, side)?;
            Ok(false)
        })?;
        Ok(())
    }

    /// `PIT_ChangeSector`: what a moving sector does to one thing.
    fn change_thing(&mut self, thing: ThinkerId) -> Result<(), Stop> {
        if self.thing_height_clip(thing)? {
            return Ok(());
        }
        let mobj = &self.thinkers[thing];
        if mobj.health <= 0 {
            // Crunch the body.
            self.set_mobj_state(thing, S_GIBS)?;
            let mobj = &mut self.thinkers[thing];
            mobj.flags &= !MF_SOLID;
            mobj.height = 0;
            mobj.radius = 0;
            return Ok(());
        }
        if mobj.flags & MF_DROPPED != 0 {
            self.remove_mobj(thing);
            return Ok(());
        }
        if mobj.flags & MF_SHOOTABLE == 0 {
            // It may be a decoration.
            return Ok(());
        }
        self.mv.nofit = 1;
        if self.mv.crushchange != 0 && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10)?;
            let mobj = &self.thinkers[thing];
            let (x, y, z) = (mobj.x, mobj.y, mobj.z.wrapping_add(mobj.height / 2));
            let blood = self.spawn_mobj(x, y, z, MT_BLOOD);
            let momx = self.random.p_sub_random() << 12;
            let momy = self.random.p_sub_random() << 12;
            let blood = &mut self.thinkers[blood];
            (blood.momx, blood.momy) = (momx, momy);
        }
        Ok(())
    }

    /// `P_ChangeSector`: puts the things right after a floor or ceiling moved,
    /// and hurts what does not fit if `crunch` is not 0. The answer is 1 if
    /// something does not fit. Too many special lines around a thing can make
    /// it another number, too, which is neither yes nor no.
    pub(crate) fn change_sector(&mut self, sector: usize, crunch: i32) -> Result<i32, Stop> {
        self.mv.nofit = 0;
        self.mv.crushchange = crunch;
        let bbox = self.level.sectors[sector].blockbox;
        for x in bbox[BOXLEFT]..=bbox[BOXRIGHT] {
            for y in bbox[BOXBOTTOM]..=bbox[BOXTOP] {
                self.each_thing_in_block(x, y, |game, thing| {
                    game.change_thing(thing)?;
                    Ok(true)
                })?;
            }
        }
        Ok(self.mv.nofit)
    }
}

impl Move {
    /// `SpechitOverrun`: the ninth special line and the next five wrote their
    /// address over the variables behind the list. Nobody knows what came
    /// after those.
    fn spechit_overrun(&mut self, line: usize) {
        let address = LINE_SIZE.wrapping_mul(line as u32).wrapping_add(SPECHIT_MAGIC) as i32;
        match self.spechit.len().checked_sub(MAXSPECIALCROSS + 1) {
            Some(n @ 0..=3) => self.bbox[n] = address,
            Some(4) => self.crushchange = address,
            Some(5) => self.nofit = address,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    #[test]
    fn a_wall_stops_one_direction_only() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        let id = g.player_mo();
        let mo = &mut g.thinkers[id];
        (mo.x, mo.momx, mo.momy) = (20 * FRACUNIT, -10 * FRACUNIT, 8 * FRACUNIT);
        let (x, y) = (10 * FRACUNIT, 72 * FRACUNIT);
        assert_eq!(g.try_move(id, x, y), Ok(false));
        g.slide_move(id).unwrap();
        let mo = &g.thinkers[id];
        // It stays a little off the wall, and has all of its way along it.
        assert!(mo.x > 16 * FRACUNIT && mo.x < 17 * FRACUNIT);
        assert_eq!((mo.momx, mo.y > 71 * FRACUNIT), (0, true));
    }

    #[test]
    fn what_a_ceiling_does_depends_on_the_thing() {
        // A clip that lies there, one that was dropped, and a barrel.
        let things: [&[i16]; 4] = [
            PLAYER,
            &[128, 64, 0, 2007, 7],
            &[160, 64, 0, 2007, 7],
            &[200, 64, 0, 2035, 7],
        ];
        let mut g = room(0, &things);
        g.init_new(2, 1, 1).unwrap();
        let ids: Vec<_> = g.thinkers.iter().map(|(id, _)| id).collect();
        g.thinkers[ids[2]].flags |= MF_DROPPED;
        g.level.sectors[0].ceilingheight = 8 * FRACUNIT;
        assert_eq!(g.change_sector(0, 0), Ok(1));
        assert_eq!(g.players[g.who].health, 100);
        let there = |g: &Game, n: usize| g.thinkers.mobj(ids[n]).is_some();
        assert_eq!([1, 2, 3].map(|n| there(&g, n)), [true, false, true]);
        // Every fourth tic it hurts.
        g.change_sector(0, 1).unwrap();
        assert_eq!((g.players[g.who].health, g.thinkers[ids[3]].health), (90, 10));
        g.leveltime = 1;
        g.change_sector(0, 1).unwrap();
        assert_eq!(g.players[g.who].health, 90);
    }

    #[test]
    fn too_many_special_lines_write_over_other_variables() {
        let mut mv = Move::default();
        for line in 0..15 {
            mv.spechit.push(line);
            mv.spechit_overrun(line);
        }
        let address = |line: i32| 0x01c0_9c98 + line * 0x3e;
        assert_eq!(mv.bbox, [8, 9, 10, 11].map(address));
        assert_eq!((mv.crushchange, mv.nofit), (address(12), address(13)));
    }
}
