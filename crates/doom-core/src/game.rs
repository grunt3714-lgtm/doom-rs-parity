//! The game: its data, the player and the level being played. Here is how a
//! game and a level start (`g_game.c`, `P_SetupLevel` in `p_setup.c`),
//! for one player, or for more who play together in a demo.

use crate::{
    anims::PicAnims,
    automap::Automap,
    cast::Cast,
    ceilings::MAXCEILINGS,
    cheats::CheatKeys,
    defs::Defs,
    fixed::{Fixed, FRACUNIT},
    info::{MT_BRUISERSHOT, MT_HEADSHOT, MT_TROOPSHOT, S_SARG_PAIN2, S_SARG_RUN1},
    intermission::{FinaleStage, Intermission},
    input::Input,
    items::{AM_CLIP, NUMAMMO, NUMPOWERS, NUMPSPRITES, NUMWEAPONS, WP_FIST, WP_PISTOL},
    level::{self, Level, MapThing},
    maputl::{Divline, Opening},
    menu::Menu,
    movement::Move,
    plats::MAXPLATS,
    messages::Messages,
    random::Random,
    savegame::{Save, SAVEFILES},
    sound::{Sound, START_VOLUME},
    spec::{Button, MAXBUTTONS},
    status::Status,
    stop::Stop,
    switches::init_switches,
    textures::{Flats, Textures},
    thinker::{ThinkerId, Thinkers},
    tick::{Demo, DemoSource},
    title::Title,
    wad::Wad,
};

/// Game tics in a second.
pub const TICRATE: i32 = 35;

// Skill levels (`skill_t`).
pub const SK_BABY: i32 = 0;
pub const SK_EASY: i32 = 1;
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
    pub fn of(wad: &Wad) -> GameMode {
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

/// `gamestate_t`: what the screen shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

/// `gameaction_t`: what the next tic starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameAction {
    Nothing,
    LoadLevel,
    Completed,
    /// The last level of an episode is over.
    Victory,
    /// To the next level.
    WorldDone,
    SaveGame,
    /// The demo `next_demo` starts.
    PlayDemo,
    LoadGame,
    /// The game `new_game` starts.
    NewGame,
}

// Bits of `TicCmd::buttons`.
pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u32 = 3;
/// The other bits are no buttons, but one of the two below.
pub const BT_SPECIAL: u8 = 128;
pub const BT_SPECIALMASK: u8 = 3;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
/// Where the number of the saved game is.
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u32 = 2;

/// `ticcmd_t`: what the player wants to do in a tic.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub buttons: u8,
}

// Bits of `Player::cheats`.
pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

/// Three key cards and three skull keys.
pub const NUMCARDS: usize = 6;
// Places in `Player::cards` (`card_t`).
pub const IT_BLUECARD: usize = 0;
pub const IT_YELLOWCARD: usize = 1;
pub const IT_REDCARD: usize = 2;
pub const IT_BLUESKULL: usize = 3;
pub const IT_YELLOWSKULL: usize = 4;
pub const IT_REDSKULL: usize = 5;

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

/// `player_t`, as far as it is needed yet.
#[derive(Debug, Clone, Default)]
pub struct Player {
    /// The player's thing.
    pub mo: Option<ThinkerId>,
    pub state: PlayerState,
    pub cmd: TicCmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    /// How fast `viewheight` goes back to normal.
    pub deltaviewheight: Fixed,
    /// How far the steps move the view and the weapon.
    pub bob: Fixed,
    /// Kept between levels; within one the thing's health counts.
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    /// Tics left of each power-up (`PW_` numbers), for most of them.
    pub powers: [i32; NUMPOWERS],
    pub cards: [bool; NUMCARDS],
    /// Has a backpack, which doubled `maxammo`.
    pub backpack: bool,
    pub readyweapon: usize,
    pub pendingweapon: usize,
    pub weaponowned: [bool; NUMWEAPONS],
    pub ammo: [i32; NUMAMMO],
    pub maxammo: [i32; NUMAMMO],
    /// Whether the buttons were down in the last tic.
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    /// How often this player killed each of the players.
    pub frags: [i32; MAXPLAYERS],
    /// Has been to the secret level.
    pub didsecret: bool,
    pub message: Option<String>,
    pub damagecount: i32,
    pub bonuscount: i32,
    /// Who did the last damage.
    pub attacker: Option<ThinkerId>,
    pub extralight: i32,
    pub fixedcolormap: i32,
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
            frags: self.frags,
            ..Player::default()
        };
        self.weaponowned[WP_FIST] = true;
        self.weaponowned[WP_PISTOL] = true;
        self.ammo[AM_CLIP as usize] = defs.misc.initial_bullets;
    }
}

/// `MAXPLAYERS`
pub const MAXPLAYERS: usize = 4;
/// `playeringame` when the first player is alone.
const ALONE: [bool; MAXPLAYERS] = [true, false, false, false];
/// `BODYQUESIZE`: so many bodies of players who came back stay in a level.
pub const BODYQUESIZE: usize = 32;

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
    pub anims: PicAnims,
    /// `-nomonsters`, `-fast` and `-respawn`
    pub nomonsters: bool,
    pub fast: bool,
    pub respawn: bool,

    pub gamestate: GameState,
    pub action: GameAction,
    /// The demo that is played, if there is one.
    pub demo: Option<Demo>,
    /// `singledemo`: the game quits after the demo.
    pub single_demo: bool,
    /// `defdemoname`: the demo that `GameAction::PlayDemo` starts.
    pub next_demo: DemoSource,
    pub title: Title,
    /// `d_skill`, `d_episode` and `d_map`: the game that
    /// `GameAction::NewGame` starts.
    pub new_game: (i32, i32, i32),
    /// The saved games. `savegameslot` and `savedescription` are for the next
    /// one, `load_slot` for `GameAction::LoadGame`.
    pub saves: [Option<Save>; SAVEFILES],
    pub save_slot: usize,
    /// The game that was saved last, until somebody takes it to a file.
    pub just_saved: Option<usize>,
    pub save_description: String,
    pub load_slot: usize,
    /// The size of the view that a loaded game was to be shown with.
    pub early_size: Option<(i32, bool)>,
    pub input: Input,
    pub menu: Menu,
    pub typed: CheatKeys,
    pub automap: Automap,
    /// Somebody plays, so the game can be saved and ended.
    pub usergame: bool,
    /// `viewactive`: a level is played, and its view is on the screen.
    pub view_active: bool,
    /// `I_GetTime`: the frames that were shown, those of melts, too.
    pub clock: i32,
    pub gametic: i32,
    pub paused: bool,
    /// The players who ran too fast (`turbodetected`).
    pub turbodetected: [bool; MAXPLAYERS],

    pub random: Random,
    pub sound: Sound,
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub respawn_monsters: bool,
    pub sky_texture: usize,
    /// The flat that stands for the sky.
    pub sky_flat: i32,
    pub players: [Player; MAXPLAYERS],
    /// Which of them play (`playeringame`): more than the first only in a
    /// demo.
    pub in_game: [bool; MAXPLAYERS],
    /// The player whose turn it is, or whose thing something happens to.
    /// Between turns, `consoleplayer`.
    pub who: usize,
    /// `consoleplayer`: the one at this keyboard, or who recorded the demo.
    pub console: usize,
    /// `displayplayer`: the one whose view is shown.
    pub view_player: usize,
    /// `plyr` of the status bar and `plr` of the automap: `consoleplayer` when
    /// the level started. It is another one after the end of a demo.
    pub shown: usize,
    /// More than one player can play. They share weapons and keys, and come
    /// back to life without a new start of the level.
    pub netgame: bool,
    /// `playerstarts`
    pub starts: [MapThing; MAXPLAYERS],
    /// `bodyque`: the bodies of players who came back, and `bodyqueslot`.
    pub bodies: [Option<ThinkerId>; BODYQUESIZE],
    pub body_slot: usize,

    pub level: Level,
    pub thinkers: Thinkers,
    pub leveltime: i32,
    pub total_kills: i32,
    pub total_items: i32,
    pub total_secret: i32,
    /// The lines whose wall moves sideways (`linespeciallist`).
    pub scrolling_lines: Vec<usize>,
    /// `buttonlist`: the switches that turn back.
    pub buttons: [Option<Button>; MAXBUTTONS],
    /// `switchlist`: the textures of switches, each before and after.
    pub switches: Vec<i16>,
    /// `activeplats` and `activeceilings`: what moves, in no order.
    pub active_plats: [Option<ThinkerId>; MAXPLATS],
    pub active_ceilings: [Option<ThinkerId>; MAXCEILINGS],
    /// `onground`: whether the player stood when that last mattered.
    pub onground: bool,
    /// The line with the lowest ceiling where the last move was tried.
    pub ceilingline: Option<usize>,
    /// The rest of what is known about that move.
    pub mv: Move,
    /// The opening of the line that was looked at last.
    pub opening: Opening,
    /// The way that was looked along last (`trace`).
    pub trace: Divline,
    /// `attackrange`: how far the last attack could reach. The smoke of a
    /// revenant's missile depends on it.
    pub attackrange: Fixed,
    /// `bulletslope`: how far up or down the player's bullets go.
    pub bulletslope: Fixed,
    /// Changes when the lines are looked at anew. See `Line::validcount`.
    pub validcount: i32,
    /// `braintargets`: where the last boss sends its cubes, and
    /// `braintargeton`, the next of them. They live longer than a level.
    pub braintargets: Vec<ThinkerId>,
    pub braintargeton: usize,
    /// `easy` of `A_BrainSpit`: every other cube is left out in easy games.
    /// It lives longer than a level.
    pub brain_easy: bool,
    /// The player left through the secret exit.
    pub secret_exit: bool,
    /// The level that comes next (`wminfo.next`, but from 1).
    pub next_map: i32,
    /// The screen with the statistics, after the first level.
    pub intermission: Option<Intermission>,
    /// What the end of an episode shows, and `finalecount`: for how long.
    pub finale_stage: FinaleStage,
    pub finalecount: i32,
    pub cast: Cast,
    /// `laststage` of `F_BunnyScroll`: how much of "The End" is there.
    pub finale_end: i32,

    pub status: Status,
    pub messages: Messages,
    /// The next picture starts with a melt, whatever the last one showed.
    pub force_wipe: bool,
    /// `snd_SfxVolume`: 0 to 120.
    pub sfx_volume: i32,
}

impl Game {
    /// Reads the game data. No level is loaded yet.
    pub fn new(wad: Wad) -> Result<Game, String> {
        let defs = Defs::for_wad(&wad)?;
        let textures = Textures::new(&wad)?;
        let flats = Flats::new(&wad)?;
        Ok(Game {
            mode: GameMode::of(&wad),
            anims: PicAnims::new(&wad, &defs, &textures, flats)?,
            switches: init_switches(GameMode::of(&wad), &textures, &defs.strings)?,
            defs,
            texture_translation: (0..textures.len()).collect(),
            flat_translation: (0..flats.count as i32).collect(),
            textures,
            flats,
            wad,
            nomonsters: false,
            fast: false,
            respawn: false,
            gamestate: GameState::DemoScreen,
            action: GameAction::Nothing,
            demo: None,
            single_demo: false,
            next_demo: DemoSource::default(),
            title: Title::default(),
            new_game: (0, 0, 0),
            saves: Default::default(),
            save_slot: 0,
            just_saved: None,
            save_description: String::new(),
            load_slot: 0,
            early_size: None,
            input: Input::default(),
            menu: Menu::default(),
            typed: CheatKeys::default(),
            automap: Automap::default(),
            usergame: false,
            view_active: false,
            clock: 0,
            gametic: 0,
            paused: false,
            turbodetected: [false; MAXPLAYERS],
            random: Random::default(),
            sound: Sound::default(),
            skill: SK_BABY,
            episode: 0,
            map: 0,
            respawn_monsters: false,
            sky_texture: 0,
            sky_flat: 0,
            // Not to start anew.
            players: std::array::from_fn(|_| Player {
                state: PlayerState::Live,
                ..Player::default()
            }),
            in_game: ALONE,
            who: 0,
            console: 0,
            view_player: 0,
            shown: 0,
            netgame: false,
            starts: Default::default(),
            bodies: [None; BODYQUESIZE],
            body_slot: 0,
            level: Level::default(),
            thinkers: Thinkers::default(),
            leveltime: 0,
            total_kills: 0,
            total_items: 0,
            total_secret: 0,
            scrolling_lines: Vec::new(),
            buttons: [None; MAXBUTTONS],
            onground: false,
            active_plats: [None; MAXPLATS],
            active_ceilings: [None; MAXCEILINGS],
            ceilingline: None,
            mv: Move::default(),
            opening: Opening::default(),
            trace: Divline::default(),
            attackrange: 0,
            bulletslope: 0,
            validcount: 1,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            secret_exit: false,
            next_map: 1,
            intermission: None,
            finale_stage: FinaleStage::Text,
            finalecount: 0,
            cast: Cast::default(),
            finale_end: 0,
            status: Status::default(),
            messages: Messages::default(),
            force_wipe: false,
            sfx_volume: START_VOLUME,
        })
    }

    /// `G_InitNew`
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) -> Result<(), Stop> {
        if self.paused {
            self.paused = false;
            self.sound.resume();
        }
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
        for player in &mut self.players {
            player.state = PlayerState::Reborn;
        }
        self.usergame = true;
        self.demo = None;
        self.automap.active = false;
        self.view_active = true;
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

    /// `G_DeferedInitNew`: a new game in the next tic.
    pub(crate) fn defer_new_game(&mut self, skill: i32, episode: i32, map: i32) {
        self.new_game = (skill, episode, map);
        self.action = GameAction::NewGame;
    }

    /// `G_DoNewGame`
    pub(crate) fn do_new_game(&mut self) -> Result<(), Stop> {
        self.leave_demo();
        let (skill, episode, map) = self.new_game;
        self.init_new(skill, episode, map)
    }

    /// After a demo the first player plays alone, by the usual rules.
    pub(crate) fn leave_demo(&mut self) {
        self.demo = None;
        self.respawn = false;
        self.fast = false;
        self.nomonsters = false;
        self.netgame = false;
        self.in_game = ALONE;
        (self.console, self.who) = (0, 0);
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
    pub fn load_level(&mut self) -> Result<(), Stop> {
        let sky = self.defs.strings.get("F_SKY1");
        self.sky_flat = self.flats.num_for_name(&self.wad, sky)?;
        self.gamestate = GameState::Level;
        self.force_wipe = true;
        self.turbodetected = [false; MAXPLAYERS];
        self.view_player = self.console;
        self.body_slot = 0;
        for player in &mut self.players {
            if player.state == PlayerState::Dead {
                player.state = PlayerState::Reborn;
            }
            player.frags = [0; MAXPLAYERS];
            (player.killcount, player.itemcount, player.secretcount) = (0, 0, 0);
        }

        self.total_kills = 0;
        self.total_items = 0;
        self.total_secret = 0;
        self.players[self.who].viewz = 1;
        self.leveltime = 0;
        self.start_level_sound();
        self.clear_thinkers();

        let name = match self.mode {
            GameMode::Commercial => format!("MAP{:02}", self.map),
            _ => format!("E{}M{}", self.episode, self.map),
        };
        let lump = self.wad.get_num_for_name(&name)?;
        self.level = Level::load(&self.wad, &self.textures, self.flats, lump)?;
        self.load_things(lump + 1)?;
        self.spawn_specials()?;
        self.action = GameAction::Nothing;
        self.input.release();
        self.paused = false;
        Ok(())
    }

    /// `P_InitThinkers`, when a level or a saved game starts. The last boss of
    /// a loaded game is awake already and does not look for `braintargets`
    /// again: the original goes on with its pointers to the old ones, in memory
    /// that is free but almost always unchanged.
    pub(crate) fn clear_thinkers(&mut self) {
        let old = std::mem::take(&mut self.thinkers);
        for target in &mut self.braintargets {
            *target = self.thinkers.add_gone(old[*target].clone());
        }
    }

    /// `G_ExitLevel`
    pub fn exit_level(&mut self) {
        self.secret_exit = false;
        self.action = GameAction::Completed;
    }

    /// `G_SecretExitLevel`. DOOM II can lack its secret levels.
    pub fn secret_exit_level(&mut self) {
        let has_levels = self.wad.check_num_for_name("MAP31").is_some();
        self.secret_exit = self.mode != GameMode::Commercial || has_levels;
        self.action = GameAction::Completed;
    }

    /// The numbers of the players who play.
    pub(crate) fn who_plays(&self) -> impl Iterator<Item = usize> {
        let in_game = self.in_game;
        (0..MAXPLAYERS).filter(move |&i| in_game[i])
    }

    /// Does something as one of the players.
    pub(crate) fn as_player<T>(&mut self, who: usize, act: impl FnOnce(&mut Game) -> T) -> T {
        let before = std::mem::replace(&mut self.who, who);
        let result = act(self);
        self.who = before;
        result
    }

    /// The player's thing. There is one in every level.
    pub(crate) fn player_mo(&self) -> ThinkerId {
        self.players[self.who].mo.expect("the level has a player")
    }

    /// `P_LoadThings`
    fn load_things(&mut self, lump: usize) -> Result<(), Stop> {
        for player in &mut self.players {
            player.mo = None;
        }
        for thing in level::load_things(&self.wad, lump)? {
            // The monsters of DOOM II. In DOOM the first of them ends the
            // list: nothing after it is spawned.
            if self.mode != GameMode::Commercial && matches!(thing.kind, 64..=69 | 71 | 84 | 88 | 89)
            {
                break;
            }
            self.spawn_map_thing(thing)?;
        }
        match self.who_plays().find(|&i| self.players[i].mo.is_none()) {
            Some(i) => Err(format!("P_LoadThings: Player {} start missing", i + 1).into()),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{info::*, level::MapThing, spec::Strobe, switches::SWITCHES, thinker::Thinker,
        wad::tests::build};

    fn shorts(rows: &[&[i16]]) -> Vec<u8> {
        rows.iter().flat_map(|r| r.iter()).flat_map(|n| n.to_le_bytes()).collect()
    }

    /// E1M1 is one square room, 256 wide, from (0, 0), with this special.
    pub(crate) fn room(special: i16, things: &[&[i16]]) -> Game {
        // The sky, and the switches of the shareware data.
        let switches = SWITCHES.iter().filter(|s| s.2 == 1).flat_map(|s| [s.0, s.1]);
        let names: Vec<_> = ["SKY1"].into_iter().chain(switches).collect();
        let count = names.len() as i32;
        let mut texture = count.to_le_bytes().to_vec();
        texture.extend((0..count).flat_map(|i| (4 + 4 * count + 22 * i).to_le_bytes()));
        for name in names {
            let mut padded = [0; 8];
            padded[..name.len()].copy_from_slice(name.as_bytes());
            texture.extend(padded);
            texture.extend(shorts(&[&[0, 0, 1, 1, 0, 0, 0]]));
        }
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

    pub(crate) const PLAYER: &[i16] = &[64, 64, 90, 1, 7];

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

        let player = g.players[g.who].mo.unwrap();
        let imp = g.level.sectors[0].thinglist.unwrap();
        assert_eq!(g.level.blockmap.links, [Some(imp), None, None, None]);
        let m = g.thinkers.mobj(imp).unwrap();
        assert_eq!((m.snext, m.bnext, m.angle), (Some(player), Some(player), 0x4000_0000));
        assert_ne!(m.flags & MF_AMBUSH, 0);
        assert_eq!((g.players[g.who].health, g.players[g.who].ammo), (100, [50, 0, 0, 0]));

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
        assert!(g.level.sectors[0].thinglist > g.players[g.who].mo);
        assert_eq!(g.level.blockmap.links[0], g.players[g.who].mo);
    }
}
