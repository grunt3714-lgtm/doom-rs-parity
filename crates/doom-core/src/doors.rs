//! Doors (`p_doors.c`).

use crate::{
    fixed::{Fixed, FRACUNIT},
    floors::{Plane, Step},
    game::{
        Game, IT_BLUECARD, IT_BLUESKULL, IT_REDCARD, IT_REDSKULL, IT_YELLOWCARD, IT_YELLOWSKULL,
        TICRATE,
    },
    sounds::{SFX_BDCLS, SFX_BDOPN, SFX_DORCLS, SFX_DOROPN, SFX_OOF},
    spec::{Door, DoorKind},
    stop::Stop,
    strings::{PD_BLUEK, PD_BLUEO, PD_REDK, PD_REDO, PD_YELLOWK, PD_YELLOWO},
    thinker::{Thinker, ThinkerId},
    sound::SoundOrigin,
};

pub(crate) const VDOORSPEED: Fixed = 2 * FRACUNIT;
/// How long an open door waits.
pub(crate) const VDOORWAIT: i32 = 150;

impl Game {
    /// `T_VerticalDoor`. Whether it is done.
    pub(crate) fn vertical_door(&mut self, door: &mut Door) -> Result<bool, Stop> {
        let sector = door.sector;
        let origin = SoundOrigin::Sector(sector);
        match door.direction {
            0 | 2 => self.door_waits(door),
            -1 => {
                let floor = self.level.sectors[sector].floorheight;
                let step = self.move_plane(sector, door.speed, floor, 0, Plane::Ceiling, -1)?;
                match (step, door.kind) {
                    (Step::PastDest, DoorKind::BlazeRaise | DoorKind::BlazeClose) => {
                        self.level.sectors[sector].specialdata = None;
                        self.start_sound(origin, SFX_BDCLS);
                        return Ok(true);
                    }
                    (Step::PastDest, DoorKind::Normal | DoorKind::Close) => {
                        self.level.sectors[sector].specialdata = None;
                        return Ok(true);
                    }
                    (Step::PastDest, DoorKind::Close30ThenOpen) => {
                        door.direction = 0;
                        door.topcountdown = 30 * TICRATE;
                    }
                    // These stay on what is in their way.
                    (Step::Crushed, DoorKind::BlazeClose | DoorKind::Close) => {}
                    (Step::Crushed, _) => {
                        door.direction = 1;
                        self.start_sound(origin, SFX_DOROPN);
                    }
                    _ => {}
                }
            }
            1 => {
                let top = door.topheight;
                let step = self.move_plane(sector, door.speed, top, 0, Plane::Ceiling, 1)?;
                match (step, door.kind) {
                    (Step::PastDest, DoorKind::BlazeRaise | DoorKind::Normal) => {
                        door.direction = 0;
                        door.topcountdown = door.topwait;
                    }
                    (
                        Step::PastDest,
                        DoorKind::Close30ThenOpen | DoorKind::BlazeOpen | DoorKind::Open,
                    ) => {
                        self.level.sectors[sector].specialdata = None;
                        return Ok(true);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(false)
    }

    /// A door that does not move counts down.
    fn door_waits(&mut self, door: &mut Door) {
        door.topcountdown = door.topcountdown.wrapping_sub(1);
        if door.topcountdown != 0 {
            return;
        }
        let sound = match (door.direction, door.kind) {
            // Time to go back down.
            (0, DoorKind::BlazeRaise) => {
                door.direction = -1;
                SFX_BDCLS
            }
            (0, DoorKind::Normal) => {
                door.direction = -1;
                SFX_DORCLS
            }
            (0, DoorKind::Close30ThenOpen) => {
                door.direction = 1;
                SFX_DOROPN
            }
            (2, DoorKind::RaiseIn5Mins) => {
                door.direction = 1;
                door.kind = DoorKind::Normal;
                SFX_DOROPN
            }
            _ => return,
        };
        self.start_sound(SoundOrigin::Sector(door.sector), sound);
    }

    /// Whether the player has a key for a lock. If not, `message` says so.
    fn unlocks(&mut self, keys: [usize; 2], message: &str) -> bool {
        let has_key = keys.iter().any(|&key| self.players[self.who].cards[key]);
        if !has_key {
            self.tell(message);
            self.start_sound(SoundOrigin::Nowhere, SFX_OOF);
        }
        has_key
    }

    /// `EV_DoLockedDoor`: doors that a switch opens, with a key.
    pub(crate) fn do_locked_door(&mut self, line: usize, kind: DoorKind, thing: ThinkerId) -> bool {
        if self.thinkers[thing].player.is_none() {
            return false;
        }
        let unlocked = match self.level.lines[line].special {
            99 | 133 => self.unlocks([IT_BLUECARD, IT_BLUESKULL], PD_BLUEO),
            134 | 135 => self.unlocks([IT_REDCARD, IT_REDSKULL], PD_REDO),
            136 | 137 => self.unlocks([IT_YELLOWCARD, IT_YELLOWSKULL], PD_YELLOWO),
            _ => true,
        };
        unlocked && self.do_door(line, kind)
    }

    /// Where a door that opens stops.
    fn door_top(&self, sector: usize) -> Fixed {
        let ceiling = self.level.lowest_ceiling_surrounding(sector);
        ceiling.wrapping_sub(4 * FRACUNIT)
    }

    /// `EV_DoDoor`: whether any door starts to move.
    pub(crate) fn do_door(&mut self, line: usize, kind: DoorKind) -> bool {
        self.do_tagged_door(self.level.lines[line].tag, kind)
    }

    /// `EV_DoDoor` without a line: the death of some monsters opens doors.
    pub(crate) fn do_tagged_door(&mut self, tag: i16, kind: DoorKind) -> bool {
        let mut any = false;
        for sector in self.sectors_tagged(tag) {
            let ceiling = self.level.sectors[sector].ceilingheight;
            if self.level.sectors[sector].specialdata.is_some() {
                continue;
            }
            any = true;
            let mut door = Door {
                kind,
                sector,
                topheight: self.door_top(sector),
                speed: VDOORSPEED,
                direction: 1,
                topwait: VDOORWAIT,
                topcountdown: 0,
            };
            let mut sound = Some(SFX_DOROPN);
            match kind {
                DoorKind::BlazeClose => {
                    door.direction = -1;
                    door.speed = VDOORSPEED * 4;
                    sound = Some(SFX_BDCLS);
                }
                DoorKind::Close => {
                    door.direction = -1;
                    sound = Some(SFX_DORCLS);
                }
                DoorKind::Close30ThenOpen => {
                    door.topheight = ceiling;
                    door.direction = -1;
                    sound = Some(SFX_DORCLS);
                }
                DoorKind::BlazeRaise | DoorKind::BlazeOpen => {
                    door.speed = VDOORSPEED * 4;
                    sound = (door.topheight != ceiling).then_some(SFX_BDOPN);
                }
                DoorKind::Normal | DoorKind::Open => {
                    sound = sound.filter(|_| door.topheight != ceiling);
                }
                // No line asks for this one.
                DoorKind::RaiseIn5Mins => {}
            }
            self.add_mover(sector, Thinker::Door(door));
            if let Some(sound) = sound {
                self.start_sound(SoundOrigin::Sector(sector), sound);
            }
        }
        any
    }

    /// `EV_VerticalDoor`: opens the door behind a line by hand, or turns it
    /// around. Without a sector behind the line it is a fatal error.
    pub(crate) fn vertical_door_line(&mut self, line: usize, thing: ThinkerId) -> Result<(), Stop> {
        let ld = self.level.lines[line];
        let is_player = self.thinkers[thing].player.is_some();
        let locked = matches!(ld.special, 26..=28 | 32..=34);
        if locked && !is_player {
            return Ok(());
        }
        let unlocked = match ld.special {
            26 | 32 => self.unlocks([IT_BLUECARD, IT_BLUESKULL], PD_BLUEK),
            27 | 34 => self.unlocks([IT_YELLOWCARD, IT_YELLOWSKULL], PD_YELLOWK),
            28 | 33 => self.unlocks([IT_REDCARD, IT_REDSKULL], PD_REDK),
            _ => true,
        };
        if !unlocked {
            return Ok(());
        }
        let sector = ld.backsector.ok_or_else(|| {
            "EV_VerticalDoor: DR special type on 1-sided linedef".to_string()
        })?;

        let mover = self.level.sectors[sector].specialdata;
        if let (Some(mover), 1 | 26..=28 | 117) = (mover, ld.special) {
            self.turn_door(mover, is_player);
            return Ok(());
        }

        let blazing = matches!(ld.special, 117 | 118);
        let kind = match ld.special {
            117 => DoorKind::BlazeRaise,
            118 => DoorKind::BlazeOpen,
            31..=34 => DoorKind::Open,
            _ => DoorKind::Normal,
        };
        if matches!(ld.special, 31..=34 | 118) {
            // It stays open.
            self.level.lines[line].special = 0;
        }
        let sound = if blazing { SFX_BDOPN } else { SFX_DOROPN };
        self.start_sound(SoundOrigin::Sector(sector), sound);
        let door = Door {
            kind,
            sector,
            topheight: self.door_top(sector),
            speed: if blazing { VDOORSPEED * 4 } else { VDOORSPEED },
            direction: 1,
            topwait: VDOORWAIT,
            topcountdown: 0,
        };
        // If one that stays open moves already, there are two now.
        self.add_mover(sector, Thinker::Door(door));
        Ok(())
    }

    /// Turns around what moves a sector, as if it were a door. The original
    /// does so with whatever it finds there, and reads and writes the number
    /// that is in the place of a door's direction. This is what lies there in
    /// the reference, with pointers of 64 bits.
    fn turn_door(&mut self, mover: ThinkerId, is_player: bool) {
        let mut plat_wait = None;
        let direction = match self.thinkers.get_mut(mover) {
            Some(Thinker::Door(d)) => &mut d.direction,
            Some(Thinker::Plat(p)) => {
                // One that is stopped is not known as a lift.
                plat_wait = (!p.stopped).then_some(&mut p.wait);
                &mut p.count
            }
            Some(Thinker::Floor(f)) => &mut f.texture,
            Some(Thinker::Ceiling(c)) => &mut c.speed,
            _ => return,
        };
        if *direction == -1 {
            *direction = 1;
        } else if is_player {
            // Monsters never close a door. A lift is known, and stays where
            // it gets to.
            *plat_wait.unwrap_or(direction) = -1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ceilings::CeilingKind,
        game::tests::{room, PLAYER},
        plats::PlatKind,
    };

    /// The room is the sector with the tag of its own lines.
    fn start() -> Game {
        let mut g = room(0, &[PLAYER]);
        g.init_new(2, 1, 1).unwrap();
        g
    }

    #[test]
    fn a_door_that_shuts_and_opens_again() {
        let mut g = start();
        // Nobody is in its way.
        let id = g.player_mo();
        g.unset_thing_position(id);
        assert!(g.do_door(0, DoorKind::Close30ThenOpen));
        assert!(!g.do_door(0, DoorKind::Open), "it moves already");
        let mover = g.level.sectors[0].specialdata.unwrap();
        let Some(&mut Thinker::Door(mut door)) = g.thinkers.get_mut(mover) else {
            panic!("no door");
        };
        let mut heights = Vec::new();
        let mut tics = 0;
        loop {
            tics += 1;
            let done = g.vertical_door(&mut door).unwrap();
            heights.push(g.level.sectors[0].ceilingheight / FRACUNIT);
            if done {
                break;
            }
        }
        // One more step than its way takes shows that it is at the end.
        assert_eq!(tics, 65 + 30 * TICRATE + 65);
        assert_eq!((heights[0], heights[64], heights[tics as usize - 1]), (126, 0, 128));
        assert_eq!(g.level.sectors[0].specialdata, None);
    }

    #[test]
    fn a_key_opens_a_locked_door() {
        let mut g = start();
        g.level.lines[0].special = 133;
        let id = g.player_mo();
        assert!(!g.do_locked_door(0, DoorKind::BlazeOpen, id));
        assert_eq!(g.players[g.who].message.as_deref(), Some(PD_BLUEO));
        g.players[g.who].cards[IT_BLUESKULL] = true;
        assert!(g.do_locked_door(0, DoorKind::BlazeOpen, id));
    }

    #[test]
    fn a_door_line_changes_whatever_moves_its_sector() {
        let mut g = start();
        g.do_plat(0, PlatKind::DownWaitUpStay).unwrap();
        let lift = g.level.sectors[0].specialdata.unwrap();
        g.turn_door(lift, false);
        g.turn_door(lift, true);
        let Some(&mut Thinker::Plat(plat)) = g.thinkers.get_mut(lift) else {
            panic!("no lift");
        };
        assert_eq!((plat.wait, plat.count), (-1, 0));

        let mut g = start();
        g.do_ceiling(0, CeilingKind::LowerToFloor);
        let ceiling = g.level.sectors[0].specialdata.unwrap();
        for speed in [-1, 1, -1] {
            g.turn_door(ceiling, true);
            let Some(&mut Thinker::Ceiling(c)) = g.thinkers.get_mut(ceiling) else {
                panic!("no ceiling");
            };
            assert_eq!(c.speed, speed);
        }
    }
}
