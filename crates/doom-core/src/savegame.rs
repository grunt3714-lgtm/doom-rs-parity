//! Saved games (`p_saveg.c`, and `G_DoSaveGame` and `G_DoLoadGame` in
//! `g_game.c`). Here they stay in memory; `savefile` turns one into bytes. The
//! original's files matter for two reasons: what they leave out is lost, and
//! they must not be too long.

use crate::{
    fixed::{Fixed, FRACBITS},
    game::{Game, GameAction, Player},
    level::{Line, Sector, Side},
    mobj::Mobj,
    stop::Stop,
    strings::GGSAVED,
    thinker::{Thinker, Thinkers},
};

/// How many games the menu shows.
pub const SAVESLOTS: usize = 6;
/// The files that a command can name: a demo has eight.
pub const SAVEFILES: usize = 8;
/// The length of a name, with its end.
pub const SAVESTRINGSIZE: usize = 24;
const VERSIONSIZE: usize = 16;
/// `SAVEGAMESIZE`: a longer file is a fatal error.
const SAVEGAMESIZE: usize = 0x2c000;

// The sizes of the original's structures in the file.
const PLAYER_SIZE: usize = 280;
const MOBJ_SIZE: usize = 154;
const SECTOR_SIZE: usize = 14;
const LINE_SIZE: usize = 6;
const SIDE_SIZE: usize = 10;

/// What is in a file.
#[derive(Debug, Clone)]
pub struct Save {
    pub description: String,
    pub(crate) skill: i32,
    pub(crate) episode: i32,
    pub(crate) map: i32,
    pub(crate) leveltime: i32,
    pub(crate) player: Player,
    pub(crate) sectors: Vec<Sector>,
    pub(crate) lines: Vec<Line>,
    pub(crate) sides: Vec<Side>,
    pub(crate) things: Vec<Mobj>,
    /// Everything else that acts, but for a few that are forgotten.
    pub(crate) specials: Vec<Thinker>,
}

/// A height or an offset, without what is behind the point.
fn whole(n: Fixed) -> Fixed {
    n >> FRACBITS << FRACBITS
}

/// The sides of a line, numbers of `Level::sides`.
fn sides_of(line: &Line) -> impl Iterator<Item = usize> {
    line.sidenum.into_iter().filter(|&n| n != -1).map(|n| n as u16 as usize)
}

/// The size of a special in the file, or `None` if it is not saved. A light
/// that flickers like fire is not.
fn special_size(thinker: &Thinker) -> Option<usize> {
    Some(match thinker {
        Thinker::Ceiling(_) => 48,
        Thinker::Door(_) => 40,
        Thinker::Floor(_) => 42,
        Thinker::Plat(_) => 56,
        Thinker::LightFlash(_) | Thinker::Strobe(_) => 36,
        Thinker::Glow(_) => 28,
        Thinker::FireFlicker(_) | Thinker::Mobj(_) | Thinker::Removed => return None,
    })
}

impl Save {
    /// The length of the file. Each thing and special has a byte for its kind
    /// before it, and starts at a multiple of 4.
    fn size(&self) -> usize {
        let header = SAVESTRINGSIZE + VERSIONSIZE + 3 + 4 + 3;
        let mut at = header.next_multiple_of(4) + PLAYER_SIZE;
        at += self.sectors.len() * SECTOR_SIZE + self.lines.len() * LINE_SIZE;
        at += self.lines.iter().flat_map(sides_of).count() * SIDE_SIZE;
        for _ in &self.things {
            at = (at + 1).next_multiple_of(4) + MOBJ_SIZE;
        }
        // The ends of the lists, and of the file.
        at += 1;
        for size in self.specials.iter().filter_map(special_size) {
            at = (at + 1).next_multiple_of(4) + size;
        }
        at + 2
    }
}

impl Game {
    /// `G_SaveGame`: the next command says it, and the tic after that does it.
    pub(crate) fn save_game(&mut self, slot: usize, description: String) {
        self.save_slot = slot;
        self.save_description = description;
        self.input.send_save();
    }

    /// `G_LoadGame`
    pub(crate) fn load_game(&mut self, slot: usize) {
        self.load_slot = slot;
        self.action = GameAction::LoadGame;
    }

    /// `G_DoSaveGame`
    pub(crate) fn do_save_game(&mut self) -> Result<(), Stop> {
        let mut specials = Vec::new();
        for (id, thinker) in self.thinkers.iter() {
            let saved = match thinker {
                // What stands still has lost its function in the original. Only
                // ceilings are looked for in another place.
                Thinker::Ceiling(c) if c.stopped => self.active_ceilings.contains(&Some(id)),
                Thinker::Plat(p) => !p.stopped,
                other => special_size(other).is_some(),
            };
            if saved {
                specials.push(thinker.clone());
            }
        }
        let save = Save {
            description: std::mem::take(&mut self.save_description),
            skill: self.skill & 0xff,
            episode: self.episode & 0xff,
            map: self.map & 0xff,
            leveltime: self.leveltime & 0xff_ffff,
            player: self.players[self.who].clone(),
            sectors: self.level.sectors.clone(),
            lines: self.level.lines.clone(),
            sides: self.level.sides.clone(),
            things: self.thinkers.mobjs().cloned().collect(),
            specials,
        };
        if save.size() > SAVEGAMESIZE {
            return Err(Stop::Fatal("Savegame buffer overrun".into()));
        }
        self.saves[self.save_slot] = Some(save);
        self.just_saved = Some(self.save_slot);
        self.action = GameAction::Nothing;
        self.tell(GGSAVED);
        Ok(())
    }

    /// `G_DoLoadGame`
    pub(crate) fn do_load_game(&mut self) -> Result<(), Stop> {
        self.action = GameAction::Nothing;
        let Some(save) = self.saves[self.load_slot].clone() else {
            return Err(Stop::Fatal("Could not load savegame".into()));
        };
        // `G_InitNew` takes this skill for that of the last game, and leaves
        // the monsters as fast as they are.
        self.skill = save.skill;
        self.init_new(save.skill, save.episode, save.map)?;
        self.leveltime = save.leveltime;

        // `P_UnArchivePlayers`
        self.players[self.who] = save.player;
        self.players[self.who].mo = None;
        self.players[self.who].message = None;
        self.players[self.who].attacker = None;
        for psprite in &mut self.players[self.who].psprites {
            psprite.state = psprite.state.filter(|&s| s > 0);
        }
        self.restore_world(&save.sectors, &save.lines, &save.sides);
        self.restore_things(save.things);
        for special in save.specials {
            self.restore_special(special)?;
        }

        // The size of the view changes now, if it was to change.
        self.early_size = self.menu.new_size.take().or(self.early_size);
        Ok(())
    }

    /// `P_UnArchiveWorld`
    fn restore_world(&mut self, sectors: &[Sector], lines: &[Line], sides: &[Side]) {
        for (s, old) in self.level.sectors.iter_mut().zip(sectors) {
            s.floorheight = whole(old.floorheight);
            s.ceilingheight = whole(old.ceilingheight);
            s.floorpic = old.floorpic;
            s.ceilingpic = old.ceilingpic;
            s.lightlevel = old.lightlevel;
            s.special = old.special;
            s.tag = old.tag;
            s.specialdata = None;
            s.soundtarget = None;
        }
        for (l, old) in self.level.lines.iter_mut().zip(lines) {
            l.flags = old.flags;
            l.special = old.special;
            l.tag = old.tag;
            for i in sides_of(old) {
                let (Some(s), Some(old)) = (self.level.sides.get_mut(i), sides.get(i)) else {
                    continue;
                };
                s.textureoffset = whole(old.textureoffset);
                s.rowoffset = whole(old.rowoffset);
                s.toptexture = old.toptexture;
                s.bottomtexture = old.bottomtexture;
                s.midtexture = old.midtexture;
            }
        }
    }

    /// `P_UnArchiveThinkers`: nobody remembers whom it was after.
    fn restore_things(&mut self, things: Vec<Mobj>) {
        self.thinkers = Thinkers::default();
        self.level.sectors.iter_mut().for_each(|s| s.thinglist = None);
        self.level.blockmap.links.fill(None);
        self.lost_braintargets = !self.braintargets.is_empty();
        for thing in things {
            let player = thing.player;
            let id = self.thinkers.add(Thinker::Mobj(Box::new(Mobj {
                target: None,
                tracer: None,
                snext: None,
                sprev: None,
                bnext: None,
                bprev: None,
                ..thing
            })));
            if let Some(player) = player {
                self.players[player].mo = Some(id);
            }
            self.set_thing_position(id);
            let mobj = &mut self.thinkers[id];
            let sector = &self.level.sectors[self.level.subsectors[mobj.subsector].sector];
            mobj.floorz = sector.floorheight;
            mobj.ceilingz = sector.ceilingheight;
        }
    }

    /// `P_UnArchiveSpecials`, for one.
    fn restore_special(&mut self, special: Thinker) -> Result<(), Stop> {
        match special {
            Thinker::Ceiling(ceiling) => {
                let id = self.add_mover(ceiling.sector, special);
                // `P_AddActiveCeiling`
                if let Some(slot) = self.active_ceilings.iter_mut().find(|c| c.is_none()) {
                    *slot = Some(id);
                }
            }
            Thinker::Plat(plat) => {
                let id = self.add_mover(plat.sector, special);
                // `P_AddActivePlat`
                let slot = self.active_plats.iter_mut().find(|p| p.is_none());
                *slot.ok_or_else(|| "P_AddActivePlat: no more plats!".to_string())? = Some(id);
            }
            Thinker::Door(door) => _ = self.add_mover(door.sector, special),
            Thinker::Floor(mut floor) => {
                floor.texture &= 0xffff;
                self.add_mover(floor.sector, Thinker::Floor(floor));
            }
            other => _ = self.thinkers.add(other),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        fixed::FRACUNIT,
        game::tests::{room, PLAYER},
        info::MT_TROOP,
        plats::PlatKind,
        spec::{Door, DoorKind, Strobe},
    };

    fn round_trip(g: &mut Game) {
        g.save_slot = 1;
        g.do_save_game().unwrap();
        g.load_game(1);
        g.do_load_game().unwrap();
    }

    #[test]
    fn a_game_goes_on_without_fractions_and_enemies() {
        let mut g = room(0, &[PLAYER, &[80, 64, 0, 3001, 7]]);
        g.init_new(2, 1, 1).unwrap();
        let imp = g.level.sectors[0].thinglist.unwrap();
        g.thinkers[imp].target = g.players[g.who].mo;
        g.thinkers[imp].health = 7;
        g.level.sectors[0].floorheight = FRACUNIT * 5 / 2;
        g.level.lines[2].flags |= 256;
        g.level.sides[0].textureoffset = -FRACUNIT / 2;
        g.players[g.who].armorpoints = 42;
        g.leveltime = 0x0100_0007;
        round_trip(&mut g);

        assert_eq!((g.leveltime, g.players[g.who].armorpoints), (7, 42));
        assert_eq!(g.level.sectors[0].floorheight, 2 * FRACUNIT);
        assert_eq!(g.level.sides[0].textureoffset, -FRACUNIT);
        assert_eq!(g.level.lines[2].flags & 256, 256);
        let kinds: Vec<_> = g.thinkers.mobjs().map(|m| (m.kind, m.health, m.floorz)).collect();
        assert_eq!(kinds[1], (MT_TROOP, 7, 2 * FRACUNIT));
        let imp = g.level.sectors[0].thinglist.unwrap();
        assert_eq!((g.thinkers[imp].target, g.thinkers[imp].snext), (None, g.players[g.who].mo));
        assert_eq!(g.thinkers[g.player_mo()].player, Some(0));
    }

    #[test]
    fn a_lift_that_stands_still_is_forgotten() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.do_plat(0, PlatKind::RaiseAndChange(24)).unwrap();
        round_trip(&mut g);
        assert!(g.level.sectors[0].specialdata.is_some());
        assert_eq!(g.active_plats[0], g.level.sectors[0].specialdata);
        g.stop_plats(0, true);
        round_trip(&mut g);
        assert_eq!((g.level.sectors[0].specialdata, g.active_plats[0]), (None, None));
    }

    #[test]
    fn the_file_has_the_size_of_the_original() {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g.do_save_game().unwrap();
        // The header with its padding, the player, a sector, four lines with
        // one side, a thing after its kind and padding, and three ends.
        let size = 52 + 280 + 14 + 4 * 16;
        let with_thing = (size + 1usize).next_multiple_of(4) + 154;
        assert_eq!(g.saves[0].as_ref().unwrap().size(), with_thing + 3);

        let door = Door {
            kind: DoorKind::Normal,
            sector: 0,
            topheight: 0,
            speed: 0,
            direction: 0,
            topwait: 0,
            topcountdown: 0,
        };
        let strobe = Strobe {
            sector: 0,
            count: 0,
            minlight: 0,
            maxlight: 0,
            darktime: 0,
            brighttime: 0,
        };
        g.thinkers.add(Thinker::Door(door));
        g.thinkers.add(Thinker::Strobe(strobe));
        g.do_save_game().unwrap();
        let door = (with_thing + 2).next_multiple_of(4) + 40;
        let strobe = (door + 1).next_multiple_of(4) + 36;
        assert_eq!(g.saves[0].as_ref().unwrap().size(), strobe + 2);

        for _ in 0..1200 {
            g.thinkers.add(Thinker::Mobj(Box::default()));
        }
        assert!(matches!(g.do_save_game(), Err(Stop::Fatal(_))));
    }

    #[test]
    fn an_empty_slot_is_fatal() {
        let mut g = room(0, &[PLAYER]);
        g.load_game(3);
        assert!(matches!(g.do_load_game(), Err(Stop::Fatal(_))));
    }
}
