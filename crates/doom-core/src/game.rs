//! The game: its data, the player and the level being played. Here is how a
//! game and a level start (`g_game.c`, `P_SetupLevel` in `p_setup.c`), for
//! one player.

use crate::{
    defs::Defs,
    fixed::{Fixed, FRACUNIT},
    info::{MT_BRUISERSHOT, MT_HEADSHOT, MT_TROOPSHOT, S_SARG_PAIN2, S_SARG_RUN1},
    items::{AM_CLIP, NUMAMMO, NUMPOWERS, NUMPSPRITES, NUMWEAPONS, WP_FIST, WP_PISTOL},
    level::{self, Level},
    random::Random,
    textures::{Flats, Textures},
    thinker::{ThinkerId, Thinkers},
    wad::Wad,
};

/// Game tics in a second.
pub const TICRATE: i32 = 35;

// Skill levels (`skill_t`).
pub const SK_BABY: i32 = 0;
pub const SK_NIGHTMARE: i32 = 4;

/// Which DOOM the game data is for (`GameMode_t`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    /// One episode.
    Shareware,
    /// Three episodes.
    Registered,
    /// DOOM II: levels without episodes.
    Commercial,
    /// Four episodes.
    Retail,
}

impl GameMode {
    /// `D_IdentifyVersion`, except that DOOM II is known by its first level,
    /// not by the name of the file.
    fn of(wad: &Wad) -> GameMode {
        let has = |name| wad.check_num_for_name(name).is_some();
        if has("MAP01") {
            GameMode::Commercial
        } else if has("E4M1") {
            GameMode::Retail
        } else if has("E3M1") {
            GameMode::Registered
        } else {
            GameMode::Shareware
        }
    }
}

/// `playerstate_t`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayerState {
    Live,
    Dead,
    /// Starts anew with the next level.
    #[default]
    Reborn,
}

/// `pspdef_t`: a picture in front of the player, the weapon or its flash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Psprite {
    /// An `S_` number; `None` is not active.
    pub state: Option<i32>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

/// `player_t`, as far as starting a level needs it.
#[derive(Debug, Clone, Default)]
pub struct Player {
    /// The player's thing.
    pub mo: Option<ThinkerId>,
    pub state: PlayerState,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    /// Kept between levels; within one the thing's health counts.
    pub health: i32,
    pub readyweapon: usize,
    pub pendingweapon: usize,
    pub weaponowned: [bool; NUMWEAPONS],
    pub ammo: [i32; NUMAMMO],
    pub maxammo: [i32; NUMAMMO],
    /// Whether the buttons were down in the last tic.
    pub attackdown: bool,
    pub usedown: bool,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub message: Option<String>,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub extralight: i32,
    pub fixedcolormap: i32,
    /// Tics left of each power-up (`PW_` numbers).
    pub powers: [i32; NUMPOWERS],
    /// The weapon and its flash.
    pub psprites: [Psprite; NUMPSPRITES],
}

impl Player {
    /// `G_PlayerReborn`: everything but the counts is lost.
    pub fn reborn(&mut self, defs: &Defs) {
        *self = Player {
            state: PlayerState::Live,
            health: defs.misc.initial_health,
            readyweapon: WP_PISTOL,
            pendingweapon: WP_PISTOL,
            maxammo: defs.maxammo,
            // Do nothing before the buttons are released.
            attackdown: true,
            usedown: true,
            killcount: self.killcount,
            itemcount: self.itemcount,
            secretcount: self.secretcount,
            ..Player::default()
        };
        self.weaponowned[WP_FIST] = true;
        self.weaponowned[WP_PISTOL] = true;
        self.ammo[AM_CLIP as usize] = defs.misc.initial_bullets;
    }
}

/// The state of the game. Errors of its methods are the original's fatal
/// errors.
#[derive(Debug)]
pub struct Game {
    pub wad: Wad,
    pub mode: GameMode,
    pub defs: Defs,
    pub textures: Textures,
    pub flats: Flats,
    /// `texturetranslation` and `flattranslation`: what is drawn in place of
    /// each wall texture and flat. Animations change them.
    pub texture_translation: Vec<usize>,
    pub flat_translation: Vec<i32>,
    /// `-nomonsters`, `-fast` and `-respawn`
    pub nomonsters: bool,
    pub fast: bool,
    pub respawn: bool,

    pub random: Random,
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub respawn_monsters: bool,
    pub sky_texture: usize,
    /// The flat that stands for the sky.
    pub sky_flat: i32,
    pub player: Player,

    pub level: Level,
    pub thinkers: Thinkers,
    pub leveltime: i32,
    pub total_kills: i32,
    pub total_items: i32,
    pub total_secret: i32,
    /// The lines whose wall moves sideways (`linespeciallist`).
    pub scrolling_lines: Vec<usize>,
}

impl Game {
    /// Reads the game data. No level is loaded yet.
    pub fn new(wad: Wad) -> Result<Game, String> {
        let textures = Textures::new(&wad)?;
        let flats = Flats::new(&wad)?;
        Ok(Game {
            mode: GameMode::of(&wad),
            defs: Defs::for_wad(&wad)?,
            texture_translation: (0..textures.len()).collect(),
            flat_translation: (0..flats.count as i32).collect(),
            textures,
            flats,
            wad,
            nomonsters: false,
            fast: false,
            respawn: false,
            random: Random::default(),
            skill: SK_BABY,
            episode: 0,
            map: 0,
            respawn_monsters: false,
            sky_texture: 0,
            sky_flat: 0,
            player: Player::default(),
            level: Level::default(),
            thinkers: Thinkers::default(),
            leveltime: 0,
            total_kills: 0,
            total_items: 0,
            total_secret: 0,
            scrolling_lines: Vec::new(),
        })
    }

    /// `G_InitNew`
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) -> Result<(), String> {
        let skill = skill.min(SK_NIGHTMARE);
        let episode = match self.mode {
            GameMode::Shareware => 1,
            // Any other episode is let through, and has no levels.
            GameMode::Retail if episode == 0 => 4,
            GameMode::Retail => episode,
            GameMode::Registered | GameMode::Commercial => episode.clamp(1, 3),
        };
        let map = match self.mode {
            GameMode::Commercial => map.max(1),
            _ => map.clamp(1, 9),
        };
        self.random.clear();
        self.respawn_monsters = skill == SK_NIGHTMARE || self.respawn;
        self.set_monster_speed(skill);
        self.player.state = PlayerState::Reborn;
        self.episode = episode;
        self.map = map;
        self.skill = skill;

        let sky = match (self.mode, episode, map) {
            (GameMode::Commercial, _, ..=11) => "SKY1",
            (GameMode::Commercial, _, 12..=20) => "SKY2",
            (GameMode::Commercial, ..) => "SKY3",
            (_, 2, _) => "SKY2",
            (_, 3, _) => "SKY3",
            (_, 4, _) => "SKY4",
            _ => "SKY1",
        };
        let sky = self.defs.strings.get(sky);
        self.sky_texture = self.textures.num_for_name(sky.as_bytes())?;
        self.load_level()
    }

    /// Faster demons and fireballs in nightmare. Like the original's, this
    /// changes the tables again on every start with `-fast`.
    fn set_monster_speed(&mut self, skill: i32) {
        let demon = &mut self.defs.states[S_SARG_RUN1 as usize..=S_SARG_PAIN2 as usize];
        let speeds = if self.fast || (skill == SK_NIGHTMARE && self.skill != SK_NIGHTMARE) {
            demon.iter_mut().for_each(|s| s.tics >>= 1);
            [20, 20, 20]
        } else if skill != SK_NIGHTMARE && self.skill == SK_NIGHTMARE {
            demon.iter_mut().for_each(|s| s.tics <<= 1);
            [15, 10, 10]
        } else {
            return;
        };
        let fireballs = [MT_BRUISERSHOT, MT_HEADSHOT, MT_TROOPSHOT];
        for (kind, speed) in fireballs.into_iter().zip(speeds) {
            self.defs.mobjinfo[kind].speed = speed * FRACUNIT;
        }
    }

    /// `G_DoLoadLevel` and `P_SetupLevel`: starts the level `map`.
    pub fn load_level(&mut self) -> Result<(), String> {
        let sky = self.defs.strings.get("F_SKY1");
        self.sky_flat = self.flats.num_for_name(&self.wad, sky)?;
        if self.player.state == PlayerState::Dead {
            self.player.state = PlayerState::Reborn;
        }

        self.total_kills = 0;
        self.total_items = 0;
        self.total_secret = 0;
        self.player.killcount = 0;
        self.player.itemcount = 0;
        self.player.secretcount = 0;
        self.player.viewz = 1;
        self.leveltime = 0;
        self.thinkers = Thinkers::default();

        let name = match self.mode {
            GameMode::Commercial => format!("MAP{:02}", self.map),
            _ => format!("E{}M{}", self.episode, self.map),
        };
        let lump = self.wad.get_num_for_name(&name)?;
        self.level = Level::load(&self.wad, &self.textures, self.flats, lump)?;
        self.load_things(lump + 1)?;
        self.spawn_specials()
    }

    /// `P_LoadThings`
    fn load_things(&mut self, lump: usize) -> Result<(), String> {
        self.player.mo = None;
        for thing in level::load_things(&self.wad, lump)? {
            // The monsters of DOOM II. In DOOM the first of them ends the
            // list: nothing after it is spawned.
            if self.mode != GameMode::Commercial && matches!(thing.kind, 64..=69 | 71 | 84 | 88 | 89)
            {
                break;
            }
            self.spawn_map_thing(thing)?;
        }
        if self.player.mo.is_none() {
            return Err("P_LoadThings: Player 1 start missing".into());
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{info::*, level::MapThing, spec::Strobe, thinker::Thinker, wad::tests::build};

    fn shorts(rows: &[&[i16]]) -> Vec<u8> {
        rows.iter().flat_map(|r| r.iter()).flat_map(|n| n.to_le_bytes()).collect()
    }

    /// E1M1 is one square room, 256 wide, from (0, 0), with this special.
    pub(crate) fn room(special: i16, things: &[&[i16]]) -> Game {
        let mut texture = [1i32, 8].map(i32::to_le_bytes).concat();
        texture.extend(b"SKY1\0\0\0\0");
        texture.extend(shorts(&[&[0, 0, 1, 1, 0, 0, 0]]));
        let mut sector = shorts(&[&[0, 128]]);
        sector.extend(b"F_SKY1\0\0F_SKY1\0\0");
        sector.extend(shorts(&[&[160, special, 0]]));
        let mut side = shorts(&[&[0, 0]]);
        side.extend(b"-\0\0\0\0\0\0\0-\0\0\0\0\0\0\0-\0\0\0\0\0\0\0");
        side.extend(shorts(&[&[0]]));
        let line = |a, b| [a, b, 1, 0, 0, 0, -1];
        let lines = [line(0, 1), line(1, 2), line(2, 3), line(3, 0)];
        let lumps: [(&[u8], &[u8]); 16] = [
            (b"PNAMES", &[0; 4]),
            (b"TEXTURE1", &texture),
            (b"F_START", b""),
            (b"F_SKY1", b""),
            (b"F_END", b""),
            (b"E1M1", b""),
            (b"THINGS", &shorts(things)),
            (b"LINEDEFS", &shorts(&lines.each_ref().map(|l| &l[..]))),
            (b"SIDEDEFS", &side),
            (b"VERTEXES", &shorts(&[&[0, 0, 0, 256, 256, 256, 256, 0]])),
            (b"SEGS", &shorts(&[&[0, 1, 0x4000, 0, 0, 0]])),
            (b"SSECTORS", &shorts(&[&[1, 0]])),
            (b"NODES", b""),
            (b"SECTORS", &sector),
            (b"REJECT", b""),
            (b"BLOCKMAP", &shorts(&[&[0, 0, 2, 2, 8, 8, 8, 8, 0, -1]])),
        ];
        Game::new(Wad::new(build(b"IWAD", &lumps)).unwrap()).unwrap()
    }

    const PLAYER: &[i16] = &[64, 64, 90, 1, 7];

    #[test]
    fn a_level_starts_with_its_things_linked() {
        // An imp for every skill, one for others, one for more players, and
        // one after a monster that DOOM does not have.
        let imp = |x, options| [x, 64, 100, 3001, options];
        let things = [imp(80, 7 | 8), imp(90, 3), imp(90, 7 | 16)];
        let mut g = room(
            0,
            &[PLAYER, &things[0], &things[1], &things[2], &[0, 0, 0, 68, 7], &imp(9, 7)],
        );
        g.init_new(3, 1, 1).unwrap();
        assert_eq!((g.mode, g.total_kills), (GameMode::Shareware, 1));
        let kinds: Vec<_> = g.thinkers.mobjs().map(|m| m.kind).collect();
        assert_eq!(kinds, [MT_PLAYER, MT_TROOP]);

        let player = g.player.mo.unwrap();
        let imp = g.level.sectors[0].thinglist.unwrap();
        assert_eq!(g.level.blockmap.links, [Some(imp), None, None, None]);
        let m = g.thinkers.mobj(imp).unwrap();
        assert_eq!((m.snext, m.bnext, m.angle), (Some(player), Some(player), 0x4000_0000));
        assert_ne!(m.flags & MF_AMBUSH, 0);
        assert_eq!((g.player.health, g.player.ammo), (100, [50, 0, 0, 0]));

        g.unset_thing_position(imp);
        assert_eq!(g.level.sectors[0].thinglist, Some(player));
        assert_eq!(g.level.blockmap.links[0], Some(player));
        let m = g.thinkers.mobj(player).unwrap();
        assert_eq!((m.sprev, m.bprev), (None, None));

        // To another block, and back into the list from its other end.
        g.thinkers.mobj_mut(imp).unwrap().x = 200 * FRACUNIT;
        g.set_thing_position(imp);
        assert_eq!(g.level.blockmap.links, [Some(player), Some(imp), None, None]);
        g.unset_thing_position(player);
        assert_eq!(g.level.sectors[0].thinglist, Some(imp));
        assert_eq!(g.thinkers.mobj(imp).unwrap().snext, None);
    }

    #[test]
    fn a_level_without_a_player_or_with_unknown_things_is_fatal() {
        assert!(room(0, &[]).init_new(2, 1, 1).is_err());
        assert!(room(0, &[PLAYER, &[0, 0, 0, 4242, 7]]).init_new(2, 1, 1).is_err());
        assert!(room(0, &[PLAYER]).init_new(2, 1, 2).is_err());
        assert!(room(0, &[PLAYER]).init_new(2, 1, 1).is_ok());
    }

    #[test]
    fn special_sectors_start_thinkers() {
        let mut g = room(12, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        assert_eq!(g.level.sectors[0].special, 0);
        let (_, last) = g.thinkers.iter().last().unwrap();
        let Thinker::Strobe(s) = last else {
            panic!("{last:?}");
        };
        // Nothing is darker around it, so it goes black.
        let expected = Strobe {
            sector: 0,
            count: 1,
            minlight: 0,
            maxlight: 160,
            darktime: 35,
            brighttime: 5,
        };
        assert_eq!(*s, expected);
    }

    #[test]
    fn nightmare_changes_the_tables_and_leaving_it_changes_them_back() {
        let mut g = room(0, &[PLAYER, &[80, 64, 0, 3001, 7]]);
        let look = |g: &Game| {
            let run = g.defs.states[S_SARG_RUN1 as usize].tics;
            let speed = g.defs.mobjinfo[MT_TROOPSHOT].speed / FRACUNIT;
            (run, speed, g.thinkers.mobjs().last().unwrap().reactiontime)
        };
        let (normal, fast) = ((2, 10, 8), (1, 20, 0));
        for (skill, expected) in [(2, normal), (4, fast), (4, fast), (0, normal)] {
            g.init_new(skill, 1, 1).unwrap();
            assert_eq!(look(&g), expected);
        }
    }

    #[test]
    fn a_skill_out_of_range_picks_its_bit_modulo_32() {
        // Skill -1 looks at bit 30, which only negative options have, and
        // skill -30 at bit 1.
        let imp = |x, options| [x, 64, 0, 3001, options];
        let mut g = room(0, &[PLAYER, &imp(80, 7), &imp(90, -1 ^ 16)]);
        for (skill, kills) in [(-1, 1), (-30, 2), (i32::MIN, 1)] {
            g.init_new(skill, 1, 1).unwrap();
            assert_eq!(g.total_kills, kills, "skill {skill}");
        }
    }

    #[test]
    fn a_short_reject_table_is_padded() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        // One bit is needed; DOOM finds the size of the line lists there.
        assert_eq!(g.level.reject, [4 * 4 + 24]);
    }

    #[test]
    fn things_off_the_map_have_no_block() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        let far = MapThing {
            x: -100,
            y: 0,
            angle: 0,
            kind: 3001,
            options: 7,
        };
        g.spawn_map_thing(far).unwrap();
        assert!(g.level.sectors[0].thinglist > g.player.mo);
        assert_eq!(g.level.blockmap.links[0], g.player.mo);
    }
}
