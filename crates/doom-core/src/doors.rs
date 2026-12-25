//! Doors (`p_doors.c`): so far only those that wait.

use crate::{
    game::Game,
    sounds::{SFX_BDCLS, SFX_DORCLS, SFX_DOROPN},
    spec::{Door, DoorKind},
    stop::Stop,
    unported::SoundOrigin,
};

impl Game {
    /// `T_VerticalDoor`, for a door that does not move.
    pub(crate) fn vertical_door(&mut self, door: &mut Door) -> Result<(), Stop> {
        if door.direction != 0 && door.direction != 2 {
            return Stop::unported("T_VerticalDoor for a door that moves");
        }
        door.topcountdown = door.topcountdown.wrapping_sub(1);
        if door.topcountdown != 0 {
            return Ok(());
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
            _ => return Ok(()),
        };
        self.start_sound(SoundOrigin::Sector(door.sector), sound);
        Ok(())
    }
}
