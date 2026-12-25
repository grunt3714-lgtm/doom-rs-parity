//! Monsters, objects and the player's weapon (`r_things.c`), and the order in
//! which they and the textures with holes are drawn.

use super::{
    draw::{Paint, WallColumn},
    segs::{Clip, SIL_BOTTOM, SIL_TOP},
    Renderer, LIGHTSCALESHIFT, MAXLIGHTSCALE,
};
use crate::{
    fixed::{self, Fixed, FRACBITS, FRACUNIT},
    game::{Game, Psprite},
    info::{FF_FRAMEMASK, FF_FULLBRIGHT, MF_SHADOW, MF_TRANSLATION, MF_TRANSSHIFT},
    items::PW_INVISIBILITY,
    level::{Level, Seg},
    mobj::Mobj,
    sprites::SpriteFrame,
    tables::{finecosine, ANG45, ANGLETOFINESHIFT, FINESINE},
    video::{Patch, HEIGHT, WIDTH},
    wad::Wad,
};

/// Things after this many in a frame are not drawn.
const MAXVISSPRITES: usize = 128;

/// Things nearer than this are not drawn.
const MINZ: Fixed = 4 * FRACUNIT;

/// `BASEYCENTER`: the row of the weapon's picture in the middle of the view.
const BASEYCENTER: i32 = HEIGHT as i32 / 2;

/// Marks a column that no wall has clipped yet.
const UNCLIPPED: i32 = -2;

/// `vissprite_t`: a thing that may be visible.
#[derive(Debug, Clone, Copy)]
pub(super) struct VisSprite {
    /// The first and the last column.
    x1: i32,
    x2: i32,
    /// Where the thing is, for the side of a line it is on.
    gx: Fixed,
    gy: Fixed,
    /// Its bottom and top, for the silhouettes of walls.
    gz: Fixed,
    gzt: Fixed,
    /// The column of the picture at `x1`, and how far a column goes.
    startfrac: Fixed,
    xiscale: Fixed,
    scale: Fixed,
    texturemid: Fixed,
    /// Counted from the first sprite lump.
    patch: usize,
    /// `None` is a shadow.
    colormap: Option<usize>,
    mobjflags: i32,
}

/// The columns a picture covers (`x1`, `x2`, `startfrac`, `xiscale`).
struct Extent {
    x1: i32,
    x2: i32,
    startfrac: Fixed,
    xiscale: Fixed,
}

/// `R_PointOnSegSide`: whether a point is behind a seg.
fn behind_seg(level: &Level, x: Fixed, y: Fixed, seg: &Seg) -> bool {
    let (v1, v2) = (level.vertexes[seg.v1], level.vertexes[seg.v2]);
    let ldx = v2.x.wrapping_sub(v1.x);
    let ldy = v2.y.wrapping_sub(v1.y);
    if ldx == 0 {
        return if x <= v1.x { ldy > 0 } else { ldy < 0 };
    }
    if ldy == 0 {
        return if y <= v1.y { ldx < 0 } else { ldx > 0 };
    }
    let dx = x.wrapping_sub(v1.x);
    let dy = y.wrapping_sub(v1.y);
    // The signs can be enough.
    if ldy ^ ldx ^ dx ^ dy < 0 {
        return ldy ^ dx < 0;
    }
    fixed::mul(dy, ldx >> FRACBITS) >= fixed::mul(ldy >> FRACBITS, dx)
}

impl Renderer {
    /// The picture of a sprite's frame.
    fn sprite_frame(&self, sprite: i32, frame: i32) -> Result<&SpriteFrame, String> {
        usize::try_from(sprite)
            .ok()
            .and_then(|s| self.sprites.frames.get(s))
            .ok_or_else(|| format!("R_ProjectSprite: invalid sprite number {sprite}"))?
            .get((frame & FF_FRAMEMASK) as usize)
            .ok_or_else(|| format!("R_ProjectSprite: invalid sprite frame {sprite} : {frame}"))
    }

    /// The picture of a sprite's frame from the front, and whether to mirror it.
    pub(crate) fn front_picture<'a>(
        &self,
        wad: &'a Wad,
        sprite: i32,
        frame: i32,
    ) -> Result<(Patch<'a>, bool), String> {
        let frame = self.sprite_frame(sprite, frame)?;
        let lump = wad.lump(self.sprites.first_lump + frame.lump[0])?;
        Ok((Patch::new(lump), frame.flip[0]))
    }

    /// The columns of a picture whose origin is `tx` to the right of the
    /// middle, if any are in the view.
    fn extent(
        &self,
        tx: Fixed,
        scale: Fixed,
        iscale: Fixed,
        lump: usize,
        flip: bool,
    ) -> Option<Extent> {
        let size = self.sprites.lumps[lump];
        let column = |tx| {
            let x = self.size.centerxfrac.wrapping_add(fixed::mul(tx, scale));
            x >> FRACBITS
        };
        let left = tx.wrapping_sub(size.offset);
        let x1 = column(left);
        // One column too far is let through; its last column is before it.
        if x1 > self.size.width {
            return None;
        }
        let x2 = column(left.wrapping_add(size.width)) - 1;
        if x2 < 0 {
            return None;
        }
        let (mut startfrac, xiscale) = if flip {
            (size.width.wrapping_sub(1), iscale.wrapping_neg())
        } else {
            (0, iscale)
        };
        if x1 < 0 {
            startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(x1.wrapping_neg()));
        }
        Some(Extent {
            x1: x1.max(0),
            x2: x2.min(self.size.width - 1),
            startfrac,
            xiscale,
        })
    }

    /// `R_AddSprites`: notes the things of a sector, once in a frame.
    pub(super) fn add_sprites(&mut self, game: &Game, sector: usize) -> Result<(), String> {
        match self.sectors_seen.get_mut(sector) {
            Some(seen) if !*seen => *seen = true,
            _ => return Ok(()),
        }
        let sector = game.level.sector(sector);
        let lights = self.light_row(sector.lightlevel.into(), 0);
        let mut next = sector.thinglist;
        while let Some(thing) = next.and_then(|id| game.thinkers.mobj(id)) {
            self.project_sprite(thing, lights)?;
            next = thing.snext;
        }
        Ok(())
    }

    /// `R_ProjectSprite`: notes a thing if it might be visible. `lights` is a
    /// row of `scalelight`.
    fn project_sprite(&mut self, thing: &Mobj, lights: usize) -> Result<(), String> {
        let fine = (self.eye.angle >> ANGLETOFINESHIFT) as usize;
        let (sin, cos) = (FINESINE[fine], finecosine(fine));
        let dx = thing.x.wrapping_sub(self.eye.x);
        let dy = thing.y.wrapping_sub(self.eye.y);

        // The distance along the view.
        let tz = fixed::mul(dx, cos).wrapping_add(fixed::mul(dy, sin));
        if tz < MINZ {
            return Ok(());
        }
        let xscale = fixed::div(self.size.projection, tz);
        // To the right.
        let tx = fixed::mul(dx, sin).wrapping_sub(fixed::mul(dy, cos));
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return Ok(());
        }

        let frame = self.sprite_frame(thing.sprite, thing.frame)?;
        let side = if frame.rotate {
            let angle = self.point_to_angle(thing.x, thing.y);
            (angle
                .wrapping_sub(thing.angle)
                .wrapping_add((ANG45 / 2).wrapping_mul(9))
                >> 29) as usize
        } else {
            0
        };
        let (lump, flip) = (frame.lump[side], frame.flip[side]);
        let iscale = fixed::div(FRACUNIT, xscale);
        let Some(extent) = self.extent(tx, xscale, iscale, lump, flip) else {
            return Ok(());
        };
        if self.vissprites.len() == MAXVISSPRITES {
            return Ok(());
        }

        let detailshift = self.size.detailshift;
        let colormap = if thing.flags & MF_SHADOW != 0 {
            None
        } else if self.eye.fixedcolormap.is_some() {
            self.eye.fixedcolormap
        } else if thing.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            let i = (xscale >> (LIGHTSCALESHIFT - detailshift)) as usize;
            let i = i.min(MAXLIGHTSCALE - 1);
            Some(self.size.scalelight[lights][i].into())
        };
        let gzt = thing.z.wrapping_add(self.sprites.lumps[lump].top_offset);
        self.vissprites.push(VisSprite {
            x1: extent.x1,
            x2: extent.x2,
            gx: thing.x,
            gy: thing.y,
            gz: thing.z,
            gzt,
            startfrac: extent.startfrac,
            xiscale: extent.xiscale,
            scale: xscale.wrapping_shl(detailshift),
            texturemid: gzt.wrapping_sub(self.eye.z),
            patch: lump,
            colormap,
            mobjflags: thing.flags,
        });
        Ok(())
    }

    /// `R_DrawMasked`: the things from far to near, each after the textures
    /// with holes behind it, then the rest of those textures, then the weapon.
    pub(super) fn draw_masked(&mut self, game: &Game, screen: &mut [u8]) -> Result<(), String> {
        // `R_SortVisSprites`: of equals, the first noted is drawn first.
        let mut sprites = std::mem::take(&mut self.vissprites);
        sprites.sort_by_key(|s| s.scale);
        for sprite in &sprites {
            self.draw_sprite(game, screen, sprite)?;
        }
        for n in (0..self.drawsegs.len()).rev() {
            let (x1, x2) = (self.drawsegs[n].x1, self.drawsegs[n].x2);
            self.render_masked_seg_range(game, screen, n, x1, x2)?;
        }
        self.draw_player_sprites(game, screen)
    }

    /// `R_DrawSprite`: draws a thing where no wall hides it.
    fn draw_sprite(
        &mut self,
        game: &Game,
        screen: &mut [u8],
        spr: &VisSprite,
    ) -> Result<(), String> {
        let mut clipbot = [UNCLIPPED; WIDTH];
        let mut cliptop = [UNCLIPPED; WIDTH];
        // From the last wall to the first: the nearer ones come later.
        for n in (0..self.drawsegs.len()).rev() {
            let ds = &self.drawsegs[n];
            let masked = ds.maskedtexturecol.is_some();
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && !masked) {
                continue;
            }
            let (r1, r2) = (ds.x1.max(spr.x1), ds.x2.min(spr.x2));
            let (near, far) = (ds.scale1.max(ds.scale2), ds.scale1.min(ds.scale2));
            let seg = &game.level.segs[ds.seg];
            if near < spr.scale
                || (far < spr.scale && !behind_seg(&game.level, spr.gx, spr.gy, seg))
            {
                // The wall is behind the thing.
                self.render_masked_seg_range(game, screen, n, r1, r2)?;
                continue;
            }

            let bottom = ds.silhouette & SIL_BOTTOM != 0 && spr.gz < ds.bsilheight;
            let top = ds.silhouette & SIL_TOP != 0 && spr.gzt > ds.tsilheight;
            for x in r1..=r2 {
                let i = x as usize;
                if bottom && clipbot[i] == UNCLIPPED {
                    clipbot[i] = self.clip_at(ds.sprbottomclip, x);
                }
                if top && cliptop[i] == UNCLIPPED {
                    cliptop[i] = self.clip_at(ds.sprtopclip, x);
                }
            }
        }
        for clip in &mut clipbot {
            if *clip == UNCLIPPED {
                *clip = self.size.height;
            }
        }
        for clip in &mut cliptop {
            if *clip == UNCLIPPED {
                *clip = -1;
            }
        }
        self.draw_vis_sprite(game, screen, spr, |x| (cliptop[x], clipbot[x]))
    }

    /// `R_DrawVisSprite`: `limits` gives the rows around what is visible in a
    /// column.
    fn draw_vis_sprite(
        &mut self,
        game: &Game,
        screen: &mut [u8],
        vis: &VisSprite,
        limits: impl Fn(usize) -> (i32, i32),
    ) -> Result<(), String> {
        let patch = Patch::new(game.wad.lump(self.sprites.first_lump + vis.patch)?);
        let paint = match (vis.colormap, vis.mobjflags & MF_TRANSLATION) {
            (None, _) => Paint::Fuzz,
            (_, 0) => Paint::Plain,
            (_, player) => Paint::Translated((player >> MF_TRANSSHIFT) as u8),
        };
        let mut frac = vis.startfrac;
        for x in vis.x1..=vis.x2 {
            let column = frac >> FRACBITS;
            if column < 0 || column >= patch.width() {
                return Err("R_DrawSpriteRange: bad texturecolumn".into());
            }
            let c = WallColumn {
                x,
                yl: 0,
                yh: 0,
                iscale: vis.xiscale.wrapping_abs() >> self.size.detailshift,
                texturemid: vis.texturemid,
                colormap: vis.colormap.unwrap_or(0),
                source: patch.column(column as usize),
            };
            self.draw_masked_column(screen, c, vis.scale, limits(x as usize), paint)?;
            frac = frac.wrapping_add(vis.xiscale);
        }
        Ok(())
    }

    /// `R_DrawPlayerSprites`: the weapon in the player's hands and its flash.
    fn draw_player_sprites(&mut self, game: &Game, screen: &mut [u8]) -> Result<(), String> {
        let player = &game.players[game.view_player];
        let Some(mo) = player.mo.and_then(|id| game.thinkers.mobj(id)) else {
            return Ok(());
        };
        let sector = game.level.sector(game.level.subsectors[mo.subsector].sector);
        let lights = self.light_row(sector.lightlevel.into(), 0);
        for psp in player.psprites {
            self.draw_psprite(game, screen, psp, lights)?;
        }
        Ok(())
    }

    /// `R_DrawPSprite`
    fn draw_psprite(
        &mut self,
        game: &Game,
        screen: &mut [u8],
        psp: Psprite,
        lights: usize,
    ) -> Result<(), String> {
        let Some(state) = psp.state else {
            return Ok(());
        };
        let state = &game.defs.states[state as usize];
        let frame = self.sprite_frame(state.sprite, state.frame)?;
        let (lump, flip) = (frame.lump[0], frame.flip[0]);
        let tx = psp.sx.wrapping_sub(WIDTH as i32 / 2 * FRACUNIT);
        let (scale, iscale) = (self.size.pspritescale, self.size.pspriteiscale);
        let Some(extent) = self.extent(tx, scale, iscale, lump, flip) else {
            return Ok(());
        };

        // Invisibility blinks before it ends.
        let invisibility = game.players[game.view_player].powers[PW_INVISIBILITY];
        let colormap = if invisibility > 4 * 32 || invisibility & 8 != 0 {
            None
        } else if self.eye.fixedcolormap.is_some() {
            self.eye.fixedcolormap
        } else if state.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            Some(self.size.scalelight[lights][MAXLIGHTSCALE - 1].into())
        };
        let top = psp.sy.wrapping_sub(self.sprites.lumps[lump].top_offset);
        let vis = VisSprite {
            x1: extent.x1,
            x2: extent.x2,
            gx: 0,
            gy: 0,
            gz: 0,
            gzt: 0,
            startfrac: extent.startfrac,
            xiscale: extent.xiscale,
            scale: scale << self.size.detailshift,
            texturemid: ((BASEYCENTER << FRACBITS) + FRACUNIT / 2).wrapping_sub(top),
            patch: lump,
            colormap,
            mobjflags: 0,
        };
        let limits = (
            self.clip_at(Some(Clip::NegOne), 0),
            self.clip_at(Some(Clip::ViewHeight), 0),
        );
        self.draw_vis_sprite(game, screen, &vis, |_| limits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::tests::room,
        info::MF_NOSECTOR,
        video::tests::picture,
        wad::{tests::build, Wad},
    };

    /// A picture of one green column (0x70), three rows high, for every frame
    /// of the imp, and light tables that change nothing except the shadow's,
    /// which adds 1.
    fn game_and_renderer(things: &[&[i16]]) -> (Game, Renderer) {
        let sprite = picture((1, 3), (0, 3), &[&[(0, &[0x70; 3])]]);
        let mut maps: Vec<u8> = (0..34).flat_map(|_| 0..=255).collect();
        for color in &mut maps[6 * 256..7 * 256] {
            *color = color.wrapping_add(1);
        }
        let lumps: [(&[u8], &[u8]); 4] = [
            (b"COLORMAP", &maps),
            (b"S_START", b""),
            (b"TROOA0", &sprite),
            (b"S_END", b""),
        ];
        let sprites = Wad::new(build(b"IWAD", &lumps)).unwrap();
        let r = Renderer::new(&sprites, 9, false).unwrap();
        let mut game = room(0, things);
        game.init_new(2, 1, 1).unwrap();
        game.players[game.who].viewz = 41 * FRACUNIT;
        game.players[game.who].psprites = Default::default();
        // The level is loaded; from here on only the pictures are read.
        game.wad = sprites;
        (game, r)
    }

    const PLAYER: &[i16] = &[64, 128, 0, 1, 7];

    #[test]
    fn things_are_noted_with_their_size_and_not_too_near() {
        let imp = |x| [x, 128, 0, 3001, 7];
        let (game, mut r) = game_and_renderer(&[PLAYER, &imp(66), &imp(128), &imp(208)]);
        r.setup_frame(&game).unwrap();
        r.sectors_seen = vec![false];
        r.add_sprites(&game, 0).unwrap();
        r.add_sprites(&game, 0).unwrap();
        // The last one linked comes first. 144 columns are 45 degrees; the
        // cosine of 0 is a little less than 1.
        let scales: Vec<_> = r.vissprites.iter().map(|v| v.scale).collect();
        assert_eq!(scales, [FRACUNIT + 1, 144 * FRACUNIT / 64 + 2]);
        let v = r.vissprites[0];
        assert_eq!((v.x1, v.x2, v.gzt, v.texturemid), (144, 144, 3 << 16, -38 << 16));
    }

    #[test]
    fn a_thing_is_drawn_plain_translated_or_as_a_shadow() {
        let (mut game, mut r) = game_and_renderer(&[PLAYER, &[208, 128, 0, 3001, 7]]);
        let id = game.level.sectors[0].thinglist.unwrap();
        let flags = game.thinkers.mobj(id).unwrap().flags;
        assert_eq!(flags & (MF_SHADOW | MF_NOSECTOR), 0);
        // From 38 rows below the eye, at a scale just over 1.
        let at = |y: usize| (12 + 72 + y) * WIDTH + 16 + 144;
        for (extra, expected) in [
            (0, [9, 0x70, 0x70, 0x70, 9]),
            (1 << MF_TRANSSHIFT, [9, 0x60, 0x60, 0x60, 9]),
            (3 << MF_TRANSSHIFT, [9, 0x20, 0x20, 0x20, 9]),
            // From below, above and below.
            (MF_SHADOW, [9, 10, 11, 10, 9]),
        ] {
            game.thinkers.mobj_mut(id).unwrap().flags = flags | extra;
            r.setup_frame(&game).unwrap();
            r.sectors_seen = vec![false];
            r.add_sprites(&game, 0).unwrap();
            let mut screen = vec![9; WIDTH * HEIGHT];
            r.draw_masked(&game, &mut screen).unwrap();
            assert_eq!([38, 39, 40, 41, 42].map(|y| screen[at(y)]), expected);
            assert_eq!(screen.iter().filter(|&&p| p != 9).count(), 3);
        }
        assert_eq!(r.fuzzpos, 3);
    }

    #[test]
    fn a_frame_without_a_picture_is_fatal() {
        let (mut game, mut r) = game_and_renderer(&[PLAYER, &[208, 128, 0, 3001, 7]]);
        let id = game.level.sectors[0].thinglist.unwrap();
        for (sprite, frame, ok) in [
            (0, FF_FULLBRIGHT, true),
            (0, 1, false),
            (1, 0, false),
            (-1, 0, false),
        ] {
            let mo = game.thinkers.mobj_mut(id).unwrap();
            (mo.sprite, mo.frame) = (sprite, frame);
            r.setup_frame(&game).unwrap();
            r.sectors_seen = vec![false];
            assert_eq!(r.add_sprites(&game, 0).is_ok(), ok, "{sprite} {frame}");
        }
    }

    #[test]
    fn the_weapon_is_in_front_and_blinks_before_invisibility_ends() {
        let (mut game, mut r) = game_and_renderer(&[PLAYER]);
        let state = game.defs.states.iter().position(|s| s.sprite == 0 && s.frame == 0);
        game.players[game.who].psprites[0] = Psprite {
            state: state.map(|s| s as i32),
            tics: -1,
            sx: 160 * FRACUNIT + FRACUNIT / 2,
            sy: 100 * FRACUNIT,
        };
        for (left, shadow) in [(0, false), (129, true), (128, false), (8, true), (7, false)] {
            game.players[game.who].powers[PW_INVISIBILITY] = left;
            r.setup_frame(&game).unwrap();
            let mut screen = vec![9; WIDTH * HEIGHT];
            r.draw_masked(&game, &mut screen).unwrap();
            let drawn: Vec<_> = screen.iter().filter(|&&p| p != 9).collect();
            assert!(!drawn.is_empty());
            assert_eq!(drawn.iter().all(|&&p| p != 0x70), shadow, "{left}");
        }
    }

    #[test]
    fn sides_of_a_seg() {
        let (mut game, _) = game_and_renderer(&[PLAYER]);
        let seg = game.level.segs[0];
        let mut side = |dx: i32, dy: i32, x: i32, y: i32| {
            game.level.vertexes[seg.v2].x = game.level.vertexes[seg.v1].x + dx * FRACUNIT;
            game.level.vertexes[seg.v2].y = game.level.vertexes[seg.v1].y + dy * FRACUNIT;
            behind_seg(&game.level, x * FRACUNIT, y * FRACUNIT, &seg)
        };
        assert_eq!([side(0, 8, 0, 0), side(0, 8, 1, 0)], [true, false]);
        assert_eq!([side(8, 0, 0, 0), side(8, 0, 0, 1)], [false, true]);
        assert_eq!([side(8, 8, 1, 2), side(8, 8, 2, 1)], [true, false]);
        assert_eq!([side(8, 8, -1, 1), side(8, 8, 1, -1)], [true, false]);
        assert!(side(8, 8, 3, 3));
    }
}
