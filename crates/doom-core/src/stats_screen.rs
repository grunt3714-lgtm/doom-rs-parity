//! The pictures between two levels (`wi_stuff.c`): the map
//! with what moves on it, the statistics and the names of the levels. When they
//! come and go is in `intermission`.

use crate::{
    game::{Game, TICRATE},
    intermission::{Intermission, NetStats, Stage},
    random::Random,
    video::{self, Patch, HEIGHT, WIDTH},
};

const WI_TITLEY: i32 = 2;
const SP_STATSX: i32 = 50;
const SP_STATSY: i32 = 50;
const NG_STATSY: i32 = 50;
const NG_SPACINGX: i32 = 64;
const WI_SPACINGY: i32 = 33;
const SP_TIMEX: i32 = 16;
const SP_TIMEY: i32 = HEIGHT as i32 - 32;
const SCREENWIDTH: i32 = WIDTH as i32;

/// The secret level of an episode, counted from 0.
const SECRET_LEVEL: i32 = 8;

/// Where the levels are on the maps of the first three episodes (`lnodes`).
#[rustfmt::skip]
const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29),
     (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140),
     (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25),
     (281, 136)],
];

/// `anim_t`: a part of the map that moves. It has a place, a number of pictures
/// and, if it belongs to a level (`ANIM_LEVEL`), the number of that level.
struct Anim {
    x: i32,
    y: i32,
    pictures: i32,
    period: i32,
    level: Option<i32>,
}

const fn always(x: i32, y: i32) -> Anim {
    Anim {
        x,
        y,
        pictures: 3,
        period: TICRATE / 3,
        level: None,
    }
}

const fn of_level(level: i32, x: i32, y: i32, pictures: i32) -> Anim {
    Anim {
        x,
        y,
        pictures,
        period: TICRATE / 3,
        level: Some(level),
    }
}

/// `anims`
const ANIMS: [&[Anim]; 3] = [
    &[
        always(224, 104),
        always(184, 160),
        always(112, 136),
        always(72, 112),
        always(88, 96),
        always(64, 48),
        always(192, 40),
        always(136, 16),
        always(80, 16),
        always(64, 24),
    ],
    &[
        of_level(1, 128, 136, 1),
        of_level(2, 128, 136, 1),
        of_level(3, 128, 136, 1),
        of_level(4, 128, 136, 1),
        of_level(5, 128, 136, 1),
        of_level(6, 128, 136, 1),
        of_level(7, 128, 136, 1),
        of_level(8, 192, 144, 3),
        of_level(8, 128, 136, 1),
    ],
    &[
        always(104, 168),
        always(40, 136),
        always(160, 96),
        always(104, 80),
        always(120, 32),
        Anim {
            period: TICRATE / 4,
            ..always(40, 0)
        },
    ],
];

/// What an `Anim` shows, or -1 for nothing, and when that changes.
#[derive(Debug, Clone, Copy)]
pub struct AnimState {
    picture: i32,
    next: i32,
}

/// The parts of this episode's map. DOOM II has no maps, nor has the fourth
/// episode.
fn anims_of(episode: Option<usize>) -> &'static [Anim] {
    episode.and_then(|e| ANIMS.get(e)).copied().unwrap_or(&[])
}

impl Intermission {
    /// `WI_initAnimatedBack`
    pub(crate) fn start_anims(&mut self, random: &mut Random) {
        let start = |a: &Anim| AnimState {
            picture: -1,
            next: self.tics + 1 + a.level.map_or_else(|| random.m_random() % a.period, |_| 0),
        };
        self.anims = anims_of(self.episode).iter().map(start).collect();
    }

    /// `WI_updateAnimatedBack`
    pub(crate) fn update_anims(&mut self) {
        let anims = anims_of(self.episode).iter().zip(&mut self.anims);
        for (i, (anim, state)) in anims.enumerate() {
            if self.tics != state.next {
                continue;
            }
            match anim.level {
                None => state.picture = (state.picture + 1) % anim.pictures,
                Some(level) => {
                    // The tower waits until the statistics are gone.
                    if (self.stage == Stage::StatCount && i == 7) || self.next != level {
                        continue;
                    }
                    state.picture = (state.picture + 1).min(anim.pictures - 1);
                }
            }
            state.next = self.tics + anim.period;
        }
    }
}

/// `WI_Drawer`
pub(crate) fn draw(game: &Game, screen: &mut [u8]) -> Result<(), String> {
    match &game.intermission {
        Some(wi) => Picture { game, wi, screen }.draw(),
        None => Ok(()),
    }
}

/// The screen, and the pictures for it.
struct Picture<'a> {
    game: &'a Game,
    wi: &'a Intermission,
    screen: &'a mut [u8],
}

impl<'a> Picture<'a> {
    fn patch(&self, name: &str) -> Result<Patch<'a>, String> {
        let game = self.game;
        Ok(Patch::new(game.wad.lump_by_name(game.defs.strings.get(name))?))
    }

    fn put(&mut self, x: i32, y: i32, name: &str) -> Result<(), String> {
        let patch = self.patch(name)?;
        video::draw_patch(self.screen, x, y, patch)
    }

    fn put_centered(&mut self, y: i32, name: &str) -> Result<(), String> {
        let width = self.patch(name)?.width();
        self.put((SCREENWIDTH - width) / 2, y, name)
    }

    /// The picture with the name of a level (`lnames`).
    fn level_name(&self, level: i32) -> String {
        match self.wi.episode {
            None => format!("CWILV{level:02}"),
            Some(episode) => format!("WILV{episode}{level}"),
        }
    }

    fn draw(&mut self) -> Result<(), String> {
        let wi = self.wi;
        let background = match wi.episode {
            Some(episode @ ..3) => format!("WIMAP{episode}"),
            _ => "INTERPIC".to_string(),
        };
        self.put(0, 0, &background)?;
        self.draw_anims()?;
        match wi.stage {
            Stage::StatCount => match &wi.net {
                Some(net) => self.draw_net_stats(net),
                None => self.draw_stats(),
            },
            Stage::ShowNextLoc | Stage::NoState => self.draw_next_level(),
        }
    }

    /// `WI_drawAnimatedBack`
    fn draw_anims(&mut self) -> Result<(), String> {
        let wi = self.wi;
        let Some(episode) = wi.episode else {
            return Ok(());
        };
        for (i, (anim, state)) in anims_of(wi.episode).iter().zip(&wi.anims).enumerate() {
            if state.picture >= 0 {
                // One picture serves twice.
                let i = if (episode, i) == (1, 8) { 4 } else { i };
                let name = format!("WIA{episode}{i:02}{:02}", state.picture);
                self.put(anim.x, anim.y, &name)?;
            }
        }
        Ok(())
    }

    /// `WI_drawLF`
    fn draw_finished(&mut self) -> Result<(), String> {
        let name = self.level_name(self.wi.last);
        self.put_centered(WI_TITLEY, &name)?;
        let height = self.patch(&name)?.height();
        self.put_centered(WI_TITLEY + 5 * height / 4, "WIF")
    }

    /// `WI_drawPercent`
    fn draw_percent(&mut self, x: i32, y: i32, percent: i32) -> Result<(), String> {
        if percent < 0 {
            return Ok(());
        }
        self.put(x, y, "WIPCNT")?;
        self.draw_number(x, y, percent, None)?;
        Ok(())
    }

    /// `WI_drawNetgameStats`: a line for each player.
    fn draw_net_stats(&mut self, net: &NetStats) -> Result<(), String> {
        self.draw_finished()?;
        let star = self.patch("STFST01")?.width();
        let left = 32 + star / 2 + if self.wi.frags { 0 } else { 32 };
        let column = |i: i32| left + i * NG_SPACINGX;
        // The word that is in the French game.
        let french = self.game.wad.check_num_for_name("WIOBJ").is_some();
        let items = if french { "WIOBJ" } else { "WIOSTI" };
        let titles = ["WIOSTK", items, "WIOSTS", "WIFRGS"];
        for (i, name) in (1..).zip(titles).take(if self.wi.frags { 4 } else { 3 }) {
            let width = self.patch(name)?.width();
            self.put(column(i) - width, NG_STATSY, name)?;
        }
        let sign = self.patch("WIPCNT")?.width();
        let mut y = NG_STATSY + self.patch("WIOSTK")?.height();
        for &(who, [kills, items, secrets, frags]) in &net.rows {
            let name = format!("STPB{who}");
            let x = left - self.patch(&name)?.width();
            self.put(x, y, &name)?;
            if who == self.game.console {
                self.put(x, y, "STFST01")?;
            }
            for (i, (percent, _)) in (1..).zip([kills, items, secrets]) {
                self.draw_percent(column(i) - sign, y + 10, percent)?;
            }
            if self.wi.frags {
                self.draw_number(column(4), y + 10, frags.0, None)?;
            }
            y += WI_SPACINGY;
        }
        Ok(())
    }

    /// `WI_drawStats`
    fn draw_stats(&mut self) -> Result<(), String> {
        let wi = self.wi;
        let line = 3 * self.patch("WINUM0")?.height() / 2;

        self.draw_finished()?;
        let names = ["WIOSTK", "WIOSTI", "WISCRT2"];
        for (i, (name, (percent, _))) in (0..).zip(names.into_iter().zip(wi.parts)) {
            let y = SP_STATSY + i * line;
            self.put(SP_STATSX, y, name)?;
            self.draw_percent(SCREENWIDTH - SP_STATSX, y, percent)?;
        }

        let [(time, _), (par, _)] = wi.times;
        self.put(SP_TIMEX, SP_TIMEY, "WITIME")?;
        self.draw_time(SCREENWIDTH / 2 - SP_TIMEX, SP_TIMEY, time)?;
        if wi.episode.is_none_or(|e| e < 3) {
            self.put(SCREENWIDTH / 2 + SP_TIMEX, SP_TIMEY, "WIPAR")?;
            self.draw_time(SCREENWIDTH - SP_TIMEX, SP_TIMEY, par)?;
        }
        Ok(())
    }

    /// `WI_drawNum`: right-aligned, with so many digits or as many as it has.
    /// Returns where it starts.
    fn draw_number(&mut self, x: i32, y: i32, n: i32, digits: Option<u32>) -> Result<i32, String> {
        let negative = n < 0;
        let n = n.wrapping_abs();
        // "Not a number".
        if n == 1994 {
            return Ok(0);
        }
        let width = self.patch("WINUM0")?.width();
        let digits = digits.unwrap_or_else(|| n.checked_ilog10().unwrap_or(0) + 1);
        let (mut x, mut n) = (x, n);
        for _ in 0..digits {
            x -= width;
            self.put(x, y, &format!("WINUM{}", n % 10))?;
            n /= 10;
        }
        if negative && self.game.wad.check_num_for_name("WIMINUS").is_some() {
            x -= 8;
            self.put(x, y, "WIMINUS")?;
        }
        Ok(x)
    }

    /// `WI_drawTime`
    fn draw_time(&mut self, x: i32, y: i32, time: i32) -> Result<(), String> {
        if time < 0 {
            return Ok(());
        }
        if time > 61 * 59 {
            let width = self.patch("WISUCKS")?.width();
            return self.put(x - width, y, "WISUCKS");
        }
        let colon = self.patch("WICOLON")?.width();
        let (mut x, mut unit) = (x, 1);
        loop {
            x = self.draw_number(x, y, time / unit % 60, Some(2))? - colon;
            unit *= 60;
            if unit == 60 || time / unit != 0 {
                self.put(x, y, "WICOLON")?;
            }
            if time / unit == 0 {
                return Ok(());
            }
        }
    }

    /// `WI_drawShowNextLoc`
    fn draw_next_level(&mut self) -> Result<(), String> {
        let wi = self.wi;
        if let Some(nodes) = wi.episode.and_then(|e| LNODES.get(e)) {
            let last = if wi.last == SECRET_LEVEL { wi.next - 1 } else { wi.last };
            for &node in nodes.iter().take((last + 1) as usize) {
                self.put_on_node(node, &["WISPLAT"])?;
            }
            if wi.didsecret {
                self.put_on_node(nodes[SECRET_LEVEL as usize], &["WISPLAT"])?;
            }
            if wi.pointer_on {
                self.put_on_node(nodes[wi.next as usize], &["WIURH0", "WIURH1"])?;
            }
        }

        // `WI_drawEL`. The first secret level of DOOM II is not announced.
        if wi.episode.is_none() && wi.next == 30 {
            return Ok(());
        }
        self.put_centered(WI_TITLEY, "WIENTER")?;
        let name = self.level_name(wi.next);
        let height = self.patch(&name)?.height();
        self.put_centered(WI_TITLEY + 5 * height / 4, &name)
    }

    /// `WI_drawOnLnode`: the first of the pictures that fits on the screen.
    fn put_on_node(&mut self, (x, y): (i32, i32), names: &[&str]) -> Result<(), String> {
        for name in names {
            let patch = self.patch(name)?;
            let (left, top) = (x - patch.left_offset(), y - patch.top_offset());
            let (right, bottom) = (left + patch.width(), top + patch.height());
            if left >= 0 && right < SCREENWIDTH && top >= 0 && bottom < HEIGHT as i32 {
                return self.put(x, y, name);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tower_rises_after_the_statistics() {
        let mut wi = Intermission::default();
        (wi.episode, wi.next) = (Some(1), 8);
        wi.start_anims(&mut Random::default());
        let mut show = |page, tics| {
            wi.stage = page;
            if page == Stage::ShowNextLoc {
                wi.start_anims(&mut Random::default());
            }
            for _ in 0..tics {
                wi.tics += 1;
                wi.update_anims();
            }
            [6, 7, 8].map(|i| wi.anims[i].picture)
        };
        assert_eq!(show(Stage::StatCount, 50), [-1, -1, 0]);
        assert_eq!(show(Stage::ShowNextLoc, 1), [-1, 0, 0]);
        assert_eq!(show(Stage::NoState, 50), [-1, 2, 0]);
    }
}
