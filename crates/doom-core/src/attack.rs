//! Shots, blows and explosions: line attacks and radius attacks (`p_map.c`).

use crate::{
    fixed::{self, Fixed, FRACBITS, FRACUNIT},
    game::Game,
    info::*,
    level::{MAPBLOCKSHIFT, MAXRADIUS, ML_TWOSIDED},
    maputl::Hit,
    stop::Stop,
    tables::{finecosine, Angle, ANGLETOFINESHIFT, FINESINE},
    thinker::ThinkerId,
};

/// How far a blow reaches, and a shot.
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;

/// The slope to the upper and lower edge of the screen: nobody aims at what
/// is not in view.
const VIEWSLOPE: Fixed = 100 * FRACUNIT / 160;

type Point = (Fixed, Fixed);

impl Game {
    /// Where an attack of `shooter` starts and ends, and its height
    /// (`shootz`). Without a shooter it starts at 0 (`P_SubstNullMobj`).
    fn shot(
        &self,
        shooter: Option<ThinkerId>,
        angle: Angle,
        distance: Fixed,
    ) -> (Point, Point, Fixed) {
        let mo = shooter.map(|s| &self.thinkers[s]);
        let (x, y, z, height) = mo.map_or((0, 0, 0, 0), |m| (m.x, m.y, m.z, m.height));
        let fine = (angle >> ANGLETOFINESHIFT) as usize;
        let units = distance >> FRACBITS;
        let end = (
            x.wrapping_add(units.wrapping_mul(finecosine(fine))),
            y.wrapping_add(units.wrapping_mul(FINESINE[fine])),
        );
        let shootz = z.wrapping_add(height >> 1).wrapping_add(8 * FRACUNIT);
        ((x, y), end, shootz)
    }

    /// `P_AimLineAttack`: the nearest thing in this direction that a shot can
    /// hit (`linetarget`), and the slope to it.
    pub(crate) fn aim_line_attack(
        &mut self,
        shooter: Option<ThinkerId>,
        angle: Angle,
        distance: Fixed,
    ) -> Result<Option<(ThinkerId, Fixed)>, Stop> {
        self.attackrange = distance;
        let (start, end, shootz) = self.shot(shooter, angle, distance);
        let (mut top, mut bottom) = (VIEWSLOPE, -VIEWSLOPE);
        let mut target = None;
        // `PTR_AimTraverse`
        self.path_traverse(start, end, true, |game, frac, hit| {
            let dist = fixed::mul(distance, frac);
            let slope = |z: Fixed| fixed::div(z.wrapping_sub(shootz), dist);
            match hit {
                Hit::Line(line) => {
                    let ld = game.level.lines[line];
                    if ld.flags & ML_TWOSIDED == 0 {
                        return Ok(false);
                    }
                    // What is seen through it gets narrower.
                    let opening = game.line_opening(line);
                    if opening.bottom >= opening.top {
                        return Ok(false);
                    }
                    let [floor, ceiling] = game.steps_at(line);
                    if floor {
                        bottom = bottom.max(slope(opening.bottom));
                    }
                    if ceiling {
                        top = top.min(slope(opening.top));
                    }
                    Ok(top > bottom)
                }
                Hit::Thing(thing) => {
                    let th = &game.thinkers[thing];
                    if Some(thing) == shooter || th.flags & MF_SHOOTABLE == 0 {
                        return Ok(true);
                    }
                    let thingtop = slope(th.z.wrapping_add(th.height));
                    let thingbottom = slope(th.z);
                    if thingtop < bottom || thingbottom > top {
                        return Ok(true);
                    }
                    // Aim at the middle of what is in view.
                    let middle = thingtop.min(top).wrapping_add(thingbottom.max(bottom)) / 2;
                    target = Some((thing, middle));
                    Ok(false)
                }
            }
        })?;
        Ok(target)
    }

    /// Whether the floor and the ceiling change at a two-sided line. One that
    /// lacks its second side counts as if they did.
    fn steps_at(&self, line: usize) -> [bool; 2] {
        let ld = &self.level.lines[line];
        let Some(back) = ld.backsector else {
            return [true; 2];
        };
        let (front, back) = (&self.level.sectors[ld.frontsector], &self.level.sectors[back]);
        [
            front.floorheight != back.floorheight,
            front.ceilingheight != back.ceilingheight,
        ]
    }

    /// `P_LineAttack`: hits the first thing or wall in this direction, at this
    /// slope.
    pub(crate) fn line_attack(
        &mut self,
        shooter: ThinkerId,
        angle: Angle,
        distance: Fixed,
        aimslope: Fixed,
        damage: i32,
    ) -> Result<(), Stop> {
        self.attackrange = distance;
        let (start, end, shootz) = self.shot(Some(shooter), angle, distance);
        // `PTR_ShootTraverse`
        self.path_traverse(start, end, true, |game, frac, hit| {
            let dist = fixed::mul(distance, frac);
            let slope = |z: Fixed| fixed::div(z.wrapping_sub(shootz), dist);
            // The place of the hit, some units closer to the shooter.
            let trace = game.trace;
            let before = |units: Fixed| {
                let frac = frac.wrapping_sub(fixed::div(units * FRACUNIT, distance));
                let rise = fixed::mul(aimslope, fixed::mul(frac, distance));
                (
                    trace.x.wrapping_add(fixed::mul(trace.dx, frac)),
                    trace.y.wrapping_add(fixed::mul(trace.dy, frac)),
                    shootz.wrapping_add(rise),
                )
            };
            match hit {
                Hit::Line(line) => {
                    if game.level.lines[line].special != 0 {
                        game.shoot_special_line(shooter, line)?;
                    }
                    let ld = game.level.lines[line];
                    if ld.flags & ML_TWOSIDED != 0 {
                        let opening = game.line_opening(line);
                        let [floor, ceiling] = game.steps_at(line);
                        let hits = (floor && slope(opening.bottom) > aimslope)
                            || (ceiling && slope(opening.top) < aimslope);
                        if !hits {
                            return Ok(true);
                        }
                    }
                    let (x, y, z) = before(4);
                    let is_sky = |s: usize| {
                        i32::from(game.level.sectors[s].ceilingpic) == game.sky_flat
                    };
                    // The sky is not hit, nor a wall between two of them.
                    let above = z > game.level.sectors[ld.frontsector].ceilingheight;
                    if is_sky(ld.frontsector) && (above || ld.backsector.is_some_and(is_sky)) {
                        return Ok(false);
                    }
                    game.spawn_puff(x, y, z)?;
                    Ok(false)
                }
                Hit::Thing(thing) => {
                    let th = &game.thinkers[thing];
                    if thing == shooter
                        || th.flags & MF_SHOOTABLE == 0
                        || slope(th.z.wrapping_add(th.height)) < aimslope
                        || slope(th.z) > aimslope
                    {
                        return Ok(true);
                    }
                    let bleeds = th.flags & MF_NOBLOOD == 0;
                    let (x, y, z) = before(10);
                    if bleeds {
                        game.spawn_blood(x, y, z, damage)?;
                    } else {
                        game.spawn_puff(x, y, z)?;
                    }
                    if damage != 0 {
                        game.damage_mobj(thing, Some(shooter), Some(shooter), damage)?;
                    }
                    Ok(false)
                }
            }
        })?;
        Ok(())
    }

    /// `P_RadiusAttack`: an explosion at `spot`, which `source` is to blame
    /// for, hurts everything around that it can see.
    pub(crate) fn radius_attack(
        &mut self,
        spot: ThinkerId,
        source: Option<ThinkerId>,
        damage: i32,
    ) -> Result<(), Stop> {
        let bomb = &self.thinkers[spot];
        let map = &self.level.blockmap;
        // The original shifts `MAXRADIUS` out of the number, so this is less
        // than what a wide thing at the edge would need.
        let dist = damage.wrapping_add(MAXRADIUS).wrapping_shl(FRACBITS);
        let blocks = |at: Fixed, origin: Fixed| {
            let from = at.wrapping_sub(dist).wrapping_sub(origin) >> MAPBLOCKSHIFT;
            from..=at.wrapping_add(dist).wrapping_sub(origin) >> MAPBLOCKSHIFT
        };
        let (columns, rows) = (blocks(bomb.x, map.orgx), blocks(bomb.y, map.orgy));
        for y in rows {
            for x in columns.clone() {
                self.each_thing_in_block(x, y, |game, thing| {
                    game.blast(thing, spot, source, damage)?;
                    Ok(true)
                })?;
            }
        }
        Ok(())
    }

    /// `PIT_RadiusAttack`
    fn blast(
        &mut self,
        thing: ThinkerId,
        spot: ThinkerId,
        source: Option<ThinkerId>,
        damage: i32,
    ) -> Result<(), Stop> {
        let (th, bomb) = (&self.thinkers[thing], &self.thinkers[spot]);
        // The two big bosses do not mind.
        if th.flags & MF_SHOOTABLE == 0 || matches!(th.kind, MT_CYBORG | MT_SPIDER) {
            return Ok(());
        }
        let dx = th.x.wrapping_sub(bomb.x).wrapping_abs();
        let dy = th.y.wrapping_sub(bomb.y).wrapping_abs();
        let dist = (dx.max(dy).wrapping_sub(th.radius) >> FRACBITS).max(0);
        if dist < damage && self.check_sight(thing, spot) {
            self.damage_mobj(thing, Some(spot), source, damage - dist)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    /// The player at (64, 64) and a barrel at (192, 64), in a room with walls
    /// at 0 and 256.
    fn start() -> (Game, ThinkerId, ThinkerId) {
        let mut g = room(0, &[PLAYER, &[192, 64, 0, 2035, 7]]);
        g.init_new(2, 1, 1).unwrap();
        let ids: Vec<_> = g.thinkers.iter().map(|(id, _)| id).collect();
        (g, ids[0], ids[1])
    }

    #[test]
    fn one_aims_at_what_is_in_reach_and_in_view() {
        let (mut g, player, barrel) = start();
        let aim = |g: &mut Game, angle, distance| {
            let hit = g.aim_line_attack(Some(player), angle, distance).unwrap();
            hit.map(|(thing, _)| thing)
        };
        assert_eq!(aim(&mut g, 0, MISSILERANGE), Some(barrel));
        assert_eq!(aim(&mut g, 0, MELEERANGE), None);
        assert_eq!(aim(&mut g, 0x4000_0000, MISSILERANGE), None);
        // Too high to be in view.
        g.thinkers[barrel].z = 120 * FRACUNIT;
        assert_eq!(aim(&mut g, 0, MISSILERANGE), None);
        // Without a shooter the player is as good as any.
        g.thinkers[barrel].z = 0;
        let (diagonal, reach) = (0x2000_0000, MISSILERANGE);
        let hit = g.aim_line_attack(None, diagonal, reach).unwrap();
        assert_eq!(hit.map(|(thing, _)| thing), Some(player));
    }

    #[test]
    fn a_shot_hits_a_thing_or_leaves_a_puff_on_the_wall() {
        let (mut g, player, barrel) = start();
        // The ceiling here is sky, but the shot is below it.
        g.line_attack(player, 0x8000_0000, MISSILERANGE, 0, 5).unwrap();
        let puff = g.thinkers.mobjs().last().unwrap();
        assert_eq!((puff.kind, puff.state), (MT_PUFF, S_PUFF1));
        assert_eq!(puff.x / FRACUNIT, 4);
        assert_eq!(g.thinkers[barrel].health, 20);

        g.line_attack(player, 0, MISSILERANGE, 0, 5).unwrap();
        assert_eq!(g.thinkers.mobjs().last().unwrap().kind, MT_PUFF);
        assert_eq!(g.thinkers[barrel].health, 15);

        // Up into the sky: nothing.
        let count = g.thinkers.iter().count();
        g.line_attack(player, 0x8000_0000, MISSILERANGE, 4 * FRACUNIT, 5).unwrap();
        assert_eq!(g.thinkers.iter().count(), count);
    }

    #[test]
    fn an_explosion_hurts_less_with_the_distance() {
        let (mut g, player, barrel) = start();
        g.radius_attack(barrel, None, 128).unwrap();
        // 128 units away, less the radius of 16.
        assert_eq!(g.thinkers[player].health, 100 - 16);
        // It is where it explodes.
        assert!(g.thinkers[barrel].health <= 0);
        assert!(g.thinkers[player].momx < 0);
    }
}
