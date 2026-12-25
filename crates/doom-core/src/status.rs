//! The status bar (`st_stuff.c`, `st_lib.c`), for one player: what the face
//! does in each tic, the numbers and keys, and the colour flashes of the whole
//! screen.

use crate::{
    fixed::Fixed,
    game::{Game, Player, CF_GODMODE, NUMCARDS, TICRATE},
    items::{AM_NOAMMO, NUMWEAPONS, PW_INVULNERABILITY, PW_IRONFEET, PW_STRENGTH},
    tables::{point_to_angle2, Angle, ANG180, ANG90},
    video::{self, Patch, HEIGHT, WIDTH},
    wad::Wad,
};

/// `ST_HEIGHT`
pub const ST_HEIGHT: usize = 32;
/// `ST_Y`
const ST_Y: i32 = (HEIGHT - ST_HEIGHT) as i32;

// Palettes: the normal one, then these.
const STARTREDPALS: usize = 1;
const NUMREDPALS: usize = 8;
const STARTBONUSPALS: usize = 9;
const NUMBONUSPALS: usize = 4;
const RADIATIONPAL: usize = 13;

// The faces: `FACESTRIDE` for each of `NUMPAINFACES` degrees of health. Three
// look ahead, two to the sides, and then:
const NUMPAINFACES: i32 = 5;
const FACESTRIDE: i32 = 8;
const TURNOFFSET: i32 = 3;
const OUCHOFFSET: i32 = 5;
const EVILGRINOFFSET: i32 = 6;
const RAMPAGEOFFSET: i32 = 7;
const GODFACE: i32 = NUMPAINFACES * FACESTRIDE;
const DEADFACE: i32 = GODFACE + 1;

// How long faces stay, in tics.
const EVILGRINCOUNT: i32 = 2 * TICRATE;
const STRAIGHTFACECOUNT: i32 = TICRATE / 2;
const TURNCOUNT: i32 = TICRATE;
const RAMPAGEDELAY: i32 = 2 * TICRATE;

/// Losing more health than this at once hurts.
const MUCHPAIN: i32 = 20;

const ANG45: Angle = ANG90 / 2;

/// The state of the status bar. A new level resets a part of it.
#[derive(Debug, Clone)]
pub struct Status {
    /// `st_firsttime`: draw everything.
    first: bool,
    /// `st_palette`: the last palette that the bar has set.
    palette: Option<usize>,

    /// `st_faceindex`, and for how long.
    face: i32,
    facecount: i32,
    /// Only what is more important than the last face replaces it early.
    priority: i32,
    /// Tics until the face shows that the player goes on firing. -1: not firing.
    lastattackdown: i32,
    oldhealth: i32,
    oldweaponsowned: [bool; NUMWEAPONS],

    /// The key in each of the three boxes.
    keyboxes: [Option<usize>; 3],

    // What the icons on the screen show (`oldinum`).
    drawn_arms: [Option<usize>; 6],
    drawn_face: Option<usize>,
    drawn_keys: [Option<usize>; 3],
}

impl Default for Status {
    /// Before the first level.
    fn default() -> Status {
        Status {
            first: true,
            palette: None,
            face: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; NUMWEAPONS],
            keyboxes: [None; 3],
            drawn_arms: [None; 6],
            drawn_face: None,
            drawn_keys: [None; 3],
        }
    }
}

/// `ST_calcPainOffset`: the first face for this health.
fn pain_offset(health: i32) -> i32 {
    FACESTRIDE * ((100 - health.min(100)) * NUMPAINFACES / 101)
}

impl Game {
    /// `ST_Start`: with every new level.
    pub(crate) fn start_status(&mut self) {
        let old = &self.status;
        self.status = Status {
            // These go on.
            facecount: old.facecount,
            priority: old.priority,
            lastattackdown: old.lastattackdown,
            oldweaponsowned: self.players[self.shown].weaponowned,
            ..Status::default()
        };
    }

    /// `ST_Ticker`
    pub(crate) fn status_ticker(&mut self) {
        let random = self.random.m_random();
        let player = &self.players[self.shown];
        for (i, key) in self.status.keyboxes.iter_mut().enumerate() {
            // A skull hides a card.
            *key = [i + 3, i].into_iter().find(|&card| player.cards[card]);
        }
        self.update_face(random);
        self.status.oldhealth = self.players[self.shown].health;
    }

    /// `ST_updateFaceWidget`: dead > evil grin > turned head > straight ahead
    fn update_face(&mut self, random: i32) {
        let bad_guy_at = self.attacker_position();
        let (player, st) = (&self.players[self.shown], &mut self.status);
        let pain = pain_offset(player.health);
        let ouch = player.health.wrapping_sub(st.oldhealth) > MUCHPAIN;

        if st.priority < 10 && player.health == 0 {
            st.priority = 9;
            st.face = DEADFACE;
            st.facecount = 1;
        }

        // A new weapon.
        if st.priority < 9
            && player.bonuscount != 0
            && st.oldweaponsowned != player.weaponowned
        {
            st.oldweaponsowned = player.weaponowned;
            st.priority = 8;
            st.facecount = EVILGRINCOUNT;
            st.face = pain + EVILGRINOFFSET;
        }

        if st.priority < 8 && player.damagecount != 0 {
            if let Some((x, y)) = bad_guy_at {
                st.priority = 7;
                st.facecount = TURNCOUNT;
                st.face = pain
                    + if ouch {
                        OUCHOFFSET
                    } else {
                        let mo = &self.thinkers[player.mo.expect("the level has a player")];
                        look_at(mo.angle, point_to_angle2(mo.x, mo.y, x, y))
                    };
            }
        }

        // The player's own fault.
        if st.priority < 7 && player.damagecount != 0 {
            st.priority = if ouch { 7 } else { 6 };
            st.facecount = TURNCOUNT;
            st.face = pain + if ouch { OUCHOFFSET } else { RAMPAGEOFFSET };
        }

        if st.priority < 6 {
            if !player.attackdown {
                st.lastattackdown = -1;
            } else if st.lastattackdown == -1 {
                st.lastattackdown = RAMPAGEDELAY;
            } else {
                st.lastattackdown -= 1;
                if st.lastattackdown == 0 {
                    st.priority = 5;
                    st.face = pain + RAMPAGEOFFSET;
                    st.facecount = 1;
                    st.lastattackdown = 1;
                }
            }
        }

        let invulnerable =
            player.cheats & CF_GODMODE != 0 || player.powers[PW_INVULNERABILITY] != 0;
        if st.priority < 5 && invulnerable {
            st.priority = 4;
            st.face = GODFACE;
            st.facecount = 1;
        }

        if st.facecount == 0 {
            st.face = pain + random % 3;
            st.facecount = STRAIGHTFACECOUNT;
            st.priority = 0;
        }
        st.facecount -= 1;
    }

    /// Where the thing is that did the last damage, if it was another one. A
    /// lost soul is gone when it has died; then this is where it was last.
    fn attacker_position(&self) -> Option<(Fixed, Fixed)> {
        let player = &self.players[self.shown];
        // Without damage in this level it can be a thing of the last one.
        let hurt = player.damagecount != 0 && player.attacker != player.mo;
        let mo = &self.thinkers[player.attacker.filter(|_| hurt)?];
        Some((mo.x, mo.y))
    }
}

/// The face, from the first of its health, of a player who looks in one
/// direction and is attacked from another.
fn look_at(angle: Angle, bad_guy: Angle) -> i32 {
    let (diff, right) = if bad_guy > angle {
        let diff = bad_guy - angle;
        (diff, diff > ANG180)
    } else {
        let diff = angle - bad_guy;
        (diff, diff <= ANG180)
    };
    if diff < ANG45 {
        RAMPAGEOFFSET
    } else if right {
        TURNOFFSET
    } else {
        TURNOFFSET + 1
    }
}

/// `ST_doPaletteStuff`: the palette for the player's state.
fn palette_for(player: &Player) -> usize {
    let mut red = player.damagecount;
    let strength = player.powers[PW_STRENGTH];
    if strength != 0 {
        // Berserk fades slowly.
        red = red.max(12 - (strength >> 6));
    }
    let step = |count: i32, steps: usize| (((count + 7) >> 3) as usize).min(steps - 1);
    let suit = player.powers[PW_IRONFEET];
    if red != 0 {
        STARTREDPALS + step(red, NUMREDPALS)
    } else if player.bonuscount != 0 {
        STARTBONUSPALS + step(player.bonuscount, NUMBONUSPALS)
    } else if suit > 4 * 32 || suit & 8 != 0 {
        RADIATIONPAL
    } else {
        0
    }
}

impl Status {
    /// Everything is drawn anew.
    pub(crate) fn redraw(&mut self) {
        self.first = true;
    }

    /// The palette to set, if the bar wants another one than before.
    pub(crate) fn new_palette(&mut self, player: &Player) -> Option<usize> {
        let palette = palette_for(player);
        (self.palette.replace(palette) != Some(palette)).then_some(palette)
    }
}

/// The lumps of the bar's pictures (`ST_loadGraphics`), and the bar without
/// anything on it (`st_backing_screen`).
#[derive(Debug, Clone)]
pub struct StatusPics {
    bar: usize,
    tall: [usize; 10],
    short: [usize; 10],
    percent: usize,
    /// Of the short numbers.
    minus: Option<usize>,
    keys: [usize; NUMCARDS],
    arms_back: usize,
    /// The numbers of the weapons 2 to 7 that the player does not have.
    arms: [usize; 6],
    faces: Vec<usize>,
    backing: Vec<u8>,
}

/// `N` lumps with a number at the end of their names.
fn numbered<const N: usize>(wad: &Wad, name: &str, first: usize) -> Result<[usize; N], String> {
    let mut lumps = [0; N];
    for (i, lump) in lumps.iter_mut().enumerate() {
        *lump = wad.get_num_for_name(&format!("{name}{}", first + i))?;
    }
    Ok(lumps)
}

impl StatusPics {
    pub fn new(wad: &Wad) -> Result<StatusPics, String> {
        let mut faces = Vec::new();
        for i in 0..NUMPAINFACES {
            // Ahead, right, left, "ouch!", grin and rage.
            let names = [
                format!("STFST{i}0"),
                format!("STFST{i}1"),
                format!("STFST{i}2"),
                format!("STFTR{i}0"),
                format!("STFTL{i}0"),
                format!("STFOUCH{i}"),
                format!("STFEVL{i}"),
                format!("STFKILL{i}"),
            ];
            for name in names {
                faces.push(wad.get_num_for_name(&name)?);
            }
        }
        faces.push(wad.get_num_for_name("STFGOD0")?);
        faces.push(wad.get_num_for_name("STFDEAD0")?);
        Ok(StatusPics {
            bar: wad.get_num_for_name("STBAR")?,
            tall: numbered(wad, "STTNUM", 0)?,
            short: numbered(wad, "STYSNUM", 0)?,
            percent: wad.get_num_for_name("STTPRCNT")?,
            minus: wad.check_num_for_name("STTMINUS"),
            keys: numbered(wad, "STKEYS", 0)?,
            arms_back: wad.get_num_for_name("STARMS")?,
            arms: numbered(wad, "STGNUM", 2)?,
            faces,
            backing: vec![0; WIDTH * ST_HEIGHT],
        })
    }

    /// `ST_Drawer`, without the palette. `on` is `st_statusbaron`: the view
    /// does not cover the bar. `refresh` draws all of it, not only what has
    /// changed.
    pub(crate) fn draw(
        &mut self,
        game: &mut Game,
        screen: &mut [u8],
        on: bool,
        refresh: bool,
    ) -> Result<(), String> {
        let refresh = std::mem::take(&mut game.status.first) || refresh;
        if !on {
            return Ok(());
        }
        let wad = &game.wad;
        if refresh {
            // `ST_refreshBackground`
            video::draw_patch(&mut self.backing, 0, 0, Patch::new(wad.lump(self.bar)?))?;
            if game.netgame {
                // The colour behind the face. It is the first player's for all, as
                // the original chose it before the demo started.
                let back = wad.lump_by_name("STFB0")?;
                video::draw_patch(&mut self.backing, 143, 0, Patch::new(back))?;
            }
            let size = (WIDTH as i32, ST_HEIGHT as i32);
            video::copy_rect(&self.backing, (0, 0), size, screen, (0, ST_Y))?;
        }
        let mut bar = Bar {
            pics: self,
            wad,
            screen,
            refresh,
        };
        let (player, st) = (&game.players[game.shown], &mut game.status);

        // `ST_drawWidgets`
        let ammo = game.defs.weaponinfo[player.readyweapon].ammo;
        let ready = match usize::try_from(ammo) {
            _ if ammo == AM_NOAMMO => None,
            Ok(n) => player.ammo.get(n).copied(),
            Err(_) => None,
        };
        bar.number(&self.tall, (44, 171), ready)?;
        for (i, y) in [173, 179, 191, 185].into_iter().enumerate() {
            bar.number(&self.short, (288, y), Some(player.ammo[i]))?;
            bar.number(&self.short, (314, y), Some(player.maxammo[i]))?;
        }
        bar.percent((90, 171), player.health)?;
        bar.percent((221, 171), player.armorpoints)?;
        if refresh {
            bar.patch(self.arms_back, (104, 168))?;
        }
        for (i, drawn) in st.drawn_arms.iter_mut().enumerate() {
            let at = (111 + (i % 3) as i32 * 12, 172 + (i / 3) as i32 * 10);
            let icons = [self.arms[i], self.short[i + 2]];
            bar.icon(&icons, at, drawn, Some(player.weaponowned[i + 1].into()))?;
        }
        let face = Some(st.face as usize);
        bar.icon(&self.faces, (143, 168), &mut st.drawn_face, face)?;
        for (i, drawn) in st.drawn_keys.iter_mut().enumerate() {
            let at = (239, 171 + 10 * i as i32);
            bar.icon(&self.keys, at, drawn, st.keyboxes[i])?;
        }
        Ok(())
    }
}

/// Draws the parts of the bar (`st_lib.c`).
struct Bar<'a> {
    pics: &'a StatusPics,
    wad: &'a Wad,
    screen: &'a mut [u8],
    refresh: bool,
}

impl Bar<'_> {
    fn patch(&mut self, lump: usize, (x, y): (i32, i32)) -> Result<(), String> {
        video::draw_patch(self.screen, x, y, Patch::new(self.wad.lump(lump)?))
    }

    /// Takes away what is in a rectangle of the screen.
    fn clear(&mut self, (x, y): (i32, i32), size: (i32, i32)) -> Result<(), String> {
        if y < ST_Y {
            return Err("y - ST_Y < 0".into());
        }
        video::copy_rect(&self.pics.backing, (x, y - ST_Y), size, self.screen, (x, y))
    }

    /// `STlib_drawNum`: three digits that end at `x`. `None` is no number at
    /// all, the original's 1994.
    fn number(
        &mut self,
        digits: &[usize; 10],
        (mut x, y): (i32, i32),
        number: Option<i32>,
    ) -> Result<(), String> {
        const WIDTH: i32 = 3;
        let zero = Patch::new(self.wad.lump(digits[0])?);
        let (w, h) = (zero.width(), zero.height());
        self.clear((x - WIDTH * w, y), (w * WIDTH, h))?;
        let Some(number) = number.filter(|&n| n != 1994) else {
            return Ok(());
        };
        let mut rest = number.max(-99).abs();
        if rest == 0 {
            self.patch(digits[0], (x - w, y))?;
        }
        for _ in 0..WIDTH {
            if rest == 0 {
                break;
            }
            x -= w;
            self.patch(digits[(rest % 10) as usize], (x, y))?;
            rest /= 10;
        }
        match self.pics.minus {
            Some(minus) if number < 0 => self.patch(minus, (x - 8, y)),
            _ => Ok(()),
        }
    }

    /// `STlib_updatePercent`
    fn percent(&mut self, at: (i32, i32), number: i32) -> Result<(), String> {
        if self.refresh {
            self.patch(self.pics.percent, at)?;
        }
        let pics = self.pics;
        self.number(&pics.tall, at, Some(number))
    }

    /// `STlib_updateMultIcon`: one of several pictures. With `None` the last
    /// one stays.
    fn icon(
        &mut self,
        icons: &[usize],
        (x, y): (i32, i32),
        drawn: &mut Option<usize>,
        icon: Option<usize>,
    ) -> Result<(), String> {
        let Some(new) = icon.filter(|_| self.refresh || *drawn != icon) else {
            return Ok(());
        };
        if let Some(old) = *drawn {
            let old = Patch::new(self.wad.lump(icons[old])?);
            let at = (x - old.left_offset(), y - old.top_offset());
            self.clear(at, (old.width(), old.height()))?;
        }
        self.patch(icons[new], (x, y))?;
        *drawn = icon;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::tests::{room, PLAYER},
        items::WP_SHOTGUN,
    };

    fn playing() -> Game {
        let mut g = room(0, &[PLAYER, &[64, 128, 0, 3001, 7]]);
        g.init_new(2, 1, 1).unwrap();
        g
    }

    /// The face after another tic.
    fn face(g: &mut Game) -> i32 {
        g.status_ticker();
        g.status.face
    }

    #[test]
    fn the_face_looks_around_every_half_second() {
        let mut g = playing();
        // `M_Random` gives 8, and 17 tics later 27.
        assert_eq!(face(&mut g), 8 % 3);
        assert!((0..16).all(|_| face(&mut g) == 8 % 3));
        g.players[g.who].health = 50;
        let mut random = crate::random::Random::default();
        let next = (0..18).map(|_| random.m_random()).last().unwrap();
        assert_eq!(face(&mut g), 2 * FACESTRIDE + next % 3);
    }

    #[test]
    fn important_faces_go_first() {
        let mut g = playing();
        face(&mut g);
        g.players[g.who].powers[PW_INVULNERABILITY] = 1;
        assert_eq!(face(&mut g), GODFACE);
        // Hurt by nobody, or by the player's own rocket.
        g.players[g.who].damagecount = 9;
        g.players[g.who].attacker = g.players[g.who].mo;
        assert_eq!(face(&mut g), RAMPAGEOFFSET);
        // The imp stands ahead, and then the player turns.
        let me = g.player_mo();
        g.players[g.who].attacker = g.level.sectors[0].thinglist;
        for (angle, expected) in [
            (ANG90, RAMPAGEOFFSET),
            (0, TURNOFFSET + 1),
            (ANG180, TURNOFFSET),
        ] {
            g.status.priority = 0;
            g.thinkers[me].angle = angle;
            assert_eq!(face(&mut g), expected);
        }
        // Gone, but not forgotten.
        g.thinkers.remove(g.players[g.who].attacker.unwrap());
        g.status.priority = 0;
        assert_eq!(face(&mut g), TURNOFFSET);
        // Only a gain of health hurts this much: a bug of the original.
        g.status.priority = 0;
        g.status.oldhealth = 50;
        assert_eq!(face(&mut g), OUCHOFFSET);
        g.players[g.who].bonuscount = 6;
        g.players[g.who].weaponowned[WP_SHOTGUN] = true;
        assert_eq!(face(&mut g), EVILGRINOFFSET);
        g.players[g.who].health = 0;
        assert_eq!(face(&mut g), DEADFACE);
    }

    #[test]
    fn firing_for_two_seconds_shows() {
        let mut g = playing();
        g.players[g.who].attackdown = true;
        let tics = (0..).find(|_| face(&mut g) == RAMPAGEOFFSET).unwrap();
        assert_eq!(tics, RAMPAGEDELAY);
        // It stays, and goes on in the next level.
        g.start_status();
        assert_eq!(face(&mut g), RAMPAGEOFFSET);
    }

    #[test]
    fn a_skull_hides_a_card() {
        let mut g = playing();
        g.players[g.who].cards = [true, false, true, true, false, false];
        g.status_ticker();
        assert_eq!(g.status.keyboxes, [Some(3), None, Some(2)]);
    }

    #[test]
    fn damage_pickups_and_powers_colour_the_screen() {
        let palette = |damagecount, bonuscount, strength, ironfeet| {
            let mut p = Player {
                damagecount,
                bonuscount,
                ..Player::default()
            };
            p.powers[PW_STRENGTH] = strength;
            p.powers[PW_IRONFEET] = ironfeet;
            palette_for(&p)
        };
        assert_eq!(palette(0, 0, 0, 0), 0);
        assert_eq!(palette(1, 6, 0, 0), 2);
        assert_eq!(palette(100, 0, 0, 0), 8);
        assert_eq!(palette(0, 6, 0, 0), 10);
        assert_eq!(palette(0, 100, 0, 0), 12);
        assert_eq!(palette(0, 0, 1, 0), 3);
        assert_eq!(palette(0, 6, 12 * 64, 0), 10);
        assert_eq!([129, 128, 8, 7].map(|t| palette(0, 0, 0, t)), [13, 0, 13, 0]);

        let mut st = Status::default();
        let p = Player::default();
        assert_eq!((st.new_palette(&p), st.new_palette(&p)), (Some(0), None));
    }
}
