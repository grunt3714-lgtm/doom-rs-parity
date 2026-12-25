//! Saved games as bytes, for a program that keeps them in files. The format is
//! this port's own: the original's holds raw memory addresses, and nothing
//! compares it. What it holds is what `savegame` needs to go on.

use crate::{
    ceilings::{Ceiling, CeilingKind},
    floors::{Floor, FloorKind},
    fnv,
    game::{Player, PlayerState, Psprite, TicCmd},
    level::{Line, MapThing, Sector, Side, SlopeType},
    mobj::Mobj,
    plats::{Plat, PlatKind, PlatStatus},
    savegame::Save,
    spec::{Door, DoorKind, FireFlicker, Glow, LightFlash, Strobe},
    thinker::Thinker,
};

/// Changes with the format.
const MAGIC: &[u8] = b"doom-rs save 1\n\0";
const HASH_SIZE: usize = 8;

impl Save {
    /// `game_data` stands for the file that the game is played with. A save
    /// makes no sense with another one.
    pub fn to_bytes(&self, game_data: u64) -> Vec<u8> {
        let mut file = File { data: Vec::new(), read: None };
        // The way through the fields is the same for writing and reading, so
        // it needs something that can change.
        self.clone().pass(&mut file);
        let mut out = MAGIC.to_vec();
        out.extend(hash(game_data, &file.data).to_le_bytes());
        out.extend(file.data);
        out
    }

    pub fn from_bytes(bytes: &[u8], game_data: u64) -> Result<Save, String> {
        let rest = bytes.strip_prefix(MAGIC).ok_or("it is no saved game of this version")?;
        let (sum, data) = rest.split_at_checked(HASH_SIZE).ok_or("it is too short")?;
        if sum != hash(game_data, data).to_le_bytes() {
            return Err("it is damaged, or was saved with other game data".into());
        }
        let mut file = File { data: data.to_vec(), read: Some(0) };
        let mut save = Save::blank();
        save.pass(&mut file);
        match file.read {
            Some(at) if at == data.len() => Ok(save),
            _ => Err("it does not end where it should".into()),
        }
    }
}

fn hash(game_data: u64, data: &[u8]) -> u64 {
    fnv::fnv(fnv::fnv(fnv::INIT, &game_data.to_le_bytes()), data)
}

/// A file that is written, or read from the place `read`. Behind its end there
/// are zeros.
struct File {
    data: Vec<u8>,
    read: Option<usize>,
}

impl File {
    fn int(&mut self, value: i32) -> i32 {
        let Some(at) = &mut self.read else {
            self.data.extend(value.to_le_bytes());
            return value;
        };
        let bytes = self.data.get(*at..*at + 4).and_then(|b| b.try_into().ok());
        *at += 4;
        i32::from_le_bytes(bytes.unwrap_or_default())
    }
}

/// Something in the file. `pass` writes it, or puts what is read in its place.
trait Field {
    fn blank() -> Self;
    fn pass(&mut self, file: &mut File);
}

macro_rules! numbers {
    ($($kind:ty)*) => {$(
        impl Field for $kind {
            fn blank() -> Self {
                0
            }
            fn pass(&mut self, file: &mut File) {
                *self = file.int(*self as i32) as $kind;
            }
        }
    )*};
}
numbers!(i8 u8 i16 i32 u32 usize);

impl Field for bool {
    fn blank() -> bool {
        false
    }
    fn pass(&mut self, file: &mut File) {
        *self = file.int(i32::from(*self)) != 0;
    }
}

impl<T: Field, const N: usize> Field for [T; N] {
    fn blank() -> Self {
        std::array::from_fn(|_| T::blank())
    }
    fn pass(&mut self, file: &mut File) {
        self.iter_mut().for_each(|t| t.pass(file));
    }
}

impl<T: Field> Field for Vec<T> {
    fn blank() -> Self {
        Vec::new()
    }
    fn pass(&mut self, file: &mut File) {
        let mut count = self.len();
        count.pass(file);
        // Everything has 4 bytes or more.
        let count = count.min(file.data.len().max(self.len()));
        self.resize_with(count, T::blank);
        self.iter_mut().for_each(|t| t.pass(file));
    }
}

impl Field for String {
    fn blank() -> String {
        String::new()
    }
    fn pass(&mut self, file: &mut File) {
        let mut bytes = std::mem::take(self).into_bytes();
        bytes.pass(file);
        *self = String::from_utf8_lossy(&bytes).into_owned();
    }
}

/// -1 is `None`.
impl Field for Option<i32> {
    fn blank() -> Self {
        None
    }
    fn pass(&mut self, file: &mut File) {
        *self = Some(file.int(self.unwrap_or(-1))).filter(|&n| n != -1);
    }
}

impl Field for Option<usize> {
    fn blank() -> Self {
        None
    }
    fn pass(&mut self, file: &mut File) {
        let mut number = self.map(|n| n as i32);
        number.pass(file);
        *self = number.and_then(|n| usize::try_from(n).ok());
    }
}

/// A structure: the fields in the file, and those that loading does not need.
macro_rules! fields {
    ($kind:ident: $($field:ident)*; $($rest:ident: $value:expr),*) => {
        impl Field for $kind {
            fn blank() -> Self {
                $kind { $($field: Field::blank(),)* $($rest: $value,)* }
            }
            fn pass(&mut self, file: &mut File) {
                $(self.$field.pass(file);)*
            }
        }
    };
}

/// An enumeration: the number in the file is the place in this list.
macro_rules! kinds {
    ($kind:ident: $first:ident $($other:ident)*) => {
        impl Field for $kind {
            fn blank() -> Self {
                $kind::$first
            }
            fn pass(&mut self, file: &mut File) {
                let all = [$kind::$first, $($kind::$other),*];
                let mut at = all.iter().position(|k| k == self).unwrap_or(0);
                at.pass(file);
                *self = all.get(at).copied().unwrap_or($kind::$first);
            }
        }
    };
}

fields!(Save: description skill episode map leveltime player sectors lines sides things specials;);
fields!(Player: state cmd viewz viewheight deltaviewheight bob health armorpoints armortype powers
    cards backpack readyweapon pendingweapon weaponowned ammo maxammo attackdown usedown cheats
    refire killcount itemcount secretcount didsecret damagecount bonuscount extralight
    fixedcolormap psprites;
    mo: None, message: None, attacker: None, frags: [0; 4]);
fields!(TicCmd: forwardmove sidemove angleturn buttons;);
fields!(Psprite: state tics sx sy;);
fields!(Sector: floorheight ceilingheight floorpic ceilingpic lightlevel special tag;
    blockbox: [0; 4], soundorg: (0, 0), thinglist: None, soundtarget: None, validcount: 0,
    soundtraversed: 0, specialdata: None, lines: Vec::new());
fields!(Line: flags special tag sidenum;
    v1: 0, v2: 0, dx: 0, dy: 0, bbox: [0; 4], slopetype: SlopeType::Horizontal, frontsector: 0,
    backsector: None, validcount: 0);
fields!(Side: textureoffset rowoffset toptexture bottomtexture midtexture; sector: 0);
fields!(Mobj: x y z angle sprite frame radius height momx momy momz kind tics state flags health
    movedir movecount reactiontime threshold player lastlook spawnpoint;
    snext: None, sprev: None, bnext: None, bprev: None, subsector: 0, floorz: 0, ceilingz: 0,
    target: None, tracer: None);
fields!(MapThing: x y angle kind options;);
fields!(LightFlash: sector count maxlight minlight maxtime mintime;);
fields!(Strobe: sector count minlight maxlight darktime brighttime;);
fields!(Glow: sector minlight maxlight direction;);
fields!(FireFlicker: sector count maxlight minlight;);
fields!(Door: kind sector topheight speed direction topwait topcountdown;);
fields!(Floor: kind crush sector direction newspecial texture floordestheight speed;);
fields!(Plat: sector speed low high wait count status kind stopped;);
fields!(Ceiling: kind sector bottomheight topheight speed crush direction stopped;);

kinds!(PlayerState: Live Dead Reborn);
kinds!(DoorKind: Normal Close30ThenOpen Close Open RaiseIn5Mins BlazeRaise BlazeOpen BlazeClose);
kinds!(FloorKind: Lower LowerToLowest TurboLower Raise RaiseToNearest LowerAndChange Raise24
    Raise24AndChange RaiseToTexture RaiseCrush RaiseTurbo Raise512 DonutRaise);
kinds!(PlatStatus: Up Down Waiting);
kinds!(CeilingKind: LowerToFloor RaiseToHighest LowerAndCrush CrushAndRaise FastCrushAndRaise
    SilentCrushAndRaise);

impl Field for PlatKind {
    fn blank() -> PlatKind {
        PlatKind::PerpetualRaise
    }
    fn pass(&mut self, file: &mut File) {
        let mut number = match *self {
            PlatKind::PerpetualRaise => [0, 0],
            PlatKind::DownWaitUpStay => [1, 0],
            PlatKind::RaiseToNearestAndChange => [2, 0],
            PlatKind::RaiseAndChange(by) => [3, by],
            PlatKind::BlazeDownWaitUpStay => [4, 0],
        };
        number.pass(file);
        *self = match number {
            [1, _] => PlatKind::DownWaitUpStay,
            [2, _] => PlatKind::RaiseToNearestAndChange,
            [3, by] => PlatKind::RaiseAndChange(by),
            [4, _] => PlatKind::BlazeDownWaitUpStay,
            _ => PlatKind::PerpetualRaise,
        };
    }
}

/// Things are in a list of their own.
impl Field for Thinker {
    fn blank() -> Thinker {
        Thinker::Removed
    }
    fn pass(&mut self, file: &mut File) {
        let mut number = match self {
            Thinker::Removed | Thinker::Mobj(_) => 0,
            Thinker::LightFlash(_) => 1,
            Thinker::Strobe(_) => 2,
            Thinker::Glow(_) => 3,
            Thinker::FireFlicker(_) => 4,
            Thinker::Door(_) => 5,
            Thinker::Floor(_) => 6,
            Thinker::Plat(_) => 7,
            Thinker::Ceiling(_) => 8,
        };
        number.pass(file);
        if file.read.is_some() {
            *self = match number {
                1 => Thinker::LightFlash(Field::blank()),
                2 => Thinker::Strobe(Field::blank()),
                3 => Thinker::Glow(Field::blank()),
                4 => Thinker::FireFlicker(Field::blank()),
                5 => Thinker::Door(Field::blank()),
                6 => Thinker::Floor(Field::blank()),
                7 => Thinker::Plat(Field::blank()),
                8 => Thinker::Ceiling(Field::blank()),
                _ => Thinker::Removed,
            };
        }
        match self {
            Thinker::Removed | Thinker::Mobj(_) => {}
            Thinker::LightFlash(t) => t.pass(file),
            Thinker::Strobe(t) => t.pass(file),
            Thinker::Glow(t) => t.pass(file),
            Thinker::FireFlicker(t) => t.pass(file),
            Thinker::Door(t) => t.pass(file),
            Thinker::Floor(t) => t.pass(file),
            Thinker::Plat(t) => t.pass(file),
            Thinker::Ceiling(t) => t.pass(file),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::{
            tests::{room, PLAYER},
            Game,
        },
        sim::state_hash,
        spec::{Door, DoorKind},
    };

    /// A game with one of everything that moves a sector or its light.
    fn busy() -> Game {
        let mut g = room(0, &[PLAYER, &[80, 64, 0, 3001, 7]]);
        g.init_new(2, 1, 1).unwrap();
        g.do_plat(0, PlatKind::RaiseAndChange(24)).unwrap();
        let door = Door {
            kind: DoorKind::BlazeRaise,
            sector: 0,
            topheight: 1,
            speed: -2,
            direction: 3,
            topwait: 4,
            topcountdown: 5,
        };
        let floor = Floor { kind: FloorKind::DonutRaise, crush: 1, texture: 9, ..Field::blank() };
        let kind = CeilingKind::SilentCrushAndRaise;
        let ceiling = Ceiling { kind, speed: 7, ..Field::blank() };
        let flash = LightFlash { count: 1, maxtime: 2, ..Field::blank() };
        let strobe = Strobe { minlight: 3, brighttime: 4, ..Field::blank() };
        let glow = Glow { maxlight: 5, direction: -1, ..Field::blank() };
        let flicker = FireFlicker { count: 6, minlight: 7, ..Field::blank() };
        let specials = [
            Thinker::Door(door),
            Thinker::Floor(floor),
            Thinker::LightFlash(flash),
            Thinker::Strobe(strobe),
            Thinker::Glow(glow),
            Thinker::FireFlicker(flicker),
        ];
        for special in specials {
            g.thinkers.add(special);
        }
        let id = g.thinkers.add(Thinker::Ceiling(ceiling));
        g.active_ceilings[0] = Some(id);
        g.save_description = "one of each".into();
        g.do_save_game().unwrap();
        g
    }

    #[test]
    fn a_saved_game_is_the_same_after_a_file() {
        let mut g = busy();
        let save = g.saves[0].clone().unwrap();
        let bytes = save.to_bytes(5);
        let read = Save::from_bytes(&bytes, 5).unwrap();
        // Like the original, a saved game has no flickering fire.
        assert_eq!((read.description.as_str(), read.specials.len()), ("one of each", 7));
        assert_eq!(format!("{:?}", read.specials), format!("{:?}", save.specials));
        assert_eq!(read.to_bytes(5), bytes);

        // The game goes on in the same way from both.
        let mut after = |save: Save| {
            g.saves[0] = Some(save);
            g.do_load_game().unwrap();
            state_hash(&g)
        };
        assert_eq!(after(read), after(save));
    }

    #[test]
    fn a_file_that_cannot_be_right_is_refused() {
        let bytes = busy().saves[0].as_ref().unwrap().to_bytes(5);
        assert!(Save::from_bytes(&bytes, 6).is_err());
        assert!(Save::from_bytes(&bytes[..bytes.len() - 1], 5).is_err());
        assert!(Save::from_bytes(&bytes[..20], 5).is_err());
        assert!(Save::from_bytes(b"", 5).is_err());
        let mut damaged = bytes;
        damaged[40] ^= 1;
        assert!(Save::from_bytes(&damaged, 5).is_err());
    }
}
