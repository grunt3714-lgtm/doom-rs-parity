//! Lights that change (`p_lights.c`). `spec` starts them with the level.

use crate::{
    game::Game,
    random::Random,
    spec::{FireFlicker, Glow, LightFlash, Strobe, SLOWDARK},
};

const GLOWSPEED: i16 = 8;

/// `if (--count) return;`
fn waits(count: &mut i32) -> bool {
    *count = count.wrapping_sub(1);
    *count != 0
}

impl FireFlicker {
    /// `T_FireFlicker`. `light` is the light of its sector.
    pub(crate) fn think(&mut self, light: &mut i16, random: &mut Random) {
        if waits(&mut self.count) {
            return;
        }
        let amount = (random.p_random() & 3) * 16;
        *light = if i32::from(*light) - amount < self.minlight {
            self.minlight
        } else {
            self.maxlight - amount
        } as i16;
        self.count = 4;
    }
}

impl LightFlash {
    /// `T_LightFlash`
    pub(crate) fn think(&mut self, light: &mut i16, random: &mut Random) {
        if waits(&mut self.count) {
            return;
        }
        let time = if i32::from(*light) == self.maxlight {
            *light = self.minlight as i16;
            self.mintime
        } else {
            *light = self.maxlight as i16;
            self.maxtime
        };
        self.count = (random.p_random() & time) + 1;
    }
}

impl Strobe {
    /// `T_StrobeFlash`
    pub(crate) fn think(&mut self, light: &mut i16) {
        if waits(&mut self.count) {
            return;
        }
        if i32::from(*light) == self.minlight {
            *light = self.maxlight as i16;
            self.count = self.brighttime;
        } else {
            *light = self.minlight as i16;
            self.count = self.darktime;
        }
    }
}

impl Glow {
    /// `T_Glow`. At either end it turns without a step.
    pub(crate) fn think(&mut self, light: &mut i16) {
        if self.direction == -1 {
            let next = light.wrapping_sub(GLOWSPEED);
            if i32::from(next) <= self.minlight {
                self.direction = 1;
            } else {
                *light = next;
            }
        } else {
            let next = light.wrapping_add(GLOWSPEED);
            if i32::from(next) >= self.maxlight {
                self.direction = -1;
            } else {
                *light = next;
            }
        }
    }
}

impl Game {
    /// The sectors with the tag of a line.
    pub(crate) fn sectors_tagged_by(&self, line: usize) -> Vec<usize> {
        self.sectors_tagged(self.level.lines[line].tag)
    }

    pub(crate) fn sectors_tagged(&self, tag: i16) -> Vec<usize> {
        let sectors = self.level.sectors.iter().enumerate();
        sectors.filter(|(_, s)| s.tag == tag).map(|(i, _)| i).collect()
    }

    /// `EV_StartLightStrobing`
    pub(crate) fn start_light_strobing(&mut self, line: usize) {
        for sector in self.sectors_tagged_by(line) {
            if self.level.sectors[sector].specialdata.is_none() {
                self.spawn_strobe(sector, SLOWDARK, false);
            }
        }
    }

    /// `EV_TurnTagLightsOff`
    pub(crate) fn turn_tag_lights_off(&mut self, line: usize) {
        for sector in self.sectors_tagged_by(line) {
            let light = self.level.sectors[sector].lightlevel.into();
            let min = self.level.min_surrounding_light(sector, light);
            self.level.sectors[sector].lightlevel = min as i16;
        }
    }

    /// `EV_LightTurnOn`. 0 is the brightest light around, but only for the
    /// first sector that has any: the others get the same, like the original's.
    pub(crate) fn light_turn_on(&mut self, line: usize, mut bright: i32) {
        for sector in self.sectors_tagged_by(line) {
            if bright == 0 {
                let lights = self.level.neighbours(sector);
                bright = lights.map(|s| s.lightlevel.into()).fold(0, i32::max);
            }
            self.level.sectors[sector].lightlevel = bright as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The light after each of the first `N` tics.
    fn run<const N: usize>(mut light: i16, mut think: impl FnMut(&mut i16)) -> [i16; N] {
        [0; N].map(|_| {
            think(&mut light);
            light
        })
    }

    #[test]
    fn a_glow_turns_without_reaching_its_ends() {
        let mut g = Glow {
            sector: 0,
            minlight: 80,
            maxlight: 104,
            direction: -1,
        };
        let lights = run(104, |l| g.think(l));
        assert_eq!(lights, [96, 88, 88, 96, 96, 88, 88, 96]);
    }

    #[test]
    fn a_strobe_is_bright_for_a_shorter_time() {
        let mut s = Strobe {
            sector: 0,
            count: 1,
            minlight: 0,
            maxlight: 160,
            darktime: 3,
            brighttime: 2,
        };
        let lights = run(160, |l| s.think(l));
        assert_eq!(lights, [0, 0, 0, 160, 160, 0, 0, 0, 160]);
    }

    #[test]
    fn random_lights_use_the_games_numbers() {
        let mut random = Random::default();
        let mut f = FireFlicker {
            sector: 0,
            count: 1,
            maxlight: 160,
            minlight: 144,
        };
        // The random numbers are 8, 109, 220 and 222.
        let lights = run(160, |l| f.think(l, &mut random));
        assert_eq!(lights, [160, 160, 160, 160, 144, 144, 144, 144, 160]);
        assert_eq!(random.prndindex(), 3);

        let mut f = LightFlash {
            sector: 0,
            count: 1,
            maxlight: 160,
            minlight: 96,
            maxtime: 64,
            mintime: 7,
        };
        // 222 & 7 is 6, 241 & 64 is 64.
        let lights: [i16; 9] = run(160, |l| f.think(l, &mut random));
        assert_eq!(lights, [96, 96, 96, 96, 96, 96, 96, 160, 160]);
        assert_eq!(f.count, 64);
    }
}
