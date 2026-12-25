//! The screen melt between two pictures (`f_wipe.c`).

use crate::{
    random::Random,
    video::{HEIGHT, WIDTH},
};

/// The melt moves columns of pairs of pixels.
const COLUMNS: usize = WIDTH / 2;

/// A melt that is going on.
#[derive(Debug, Clone)]
pub struct Melt {
    /// The old and the new picture.
    start: Vec<u8>,
    end: Vec<u8>,
    /// How far each column has fallen. Below 0 it still waits.
    y: [i32; COLUMNS],
}

impl Melt {
    /// `wipe_initMelt`
    pub fn new(start: Vec<u8>, end: Vec<u8>, random: &mut Random) -> Melt {
        let mut last = -(random.m_random() % 16);
        let mut y = [last; COLUMNS];
        // The original makes one for each pixel and uses the first half.
        for i in 1..WIDTH {
            last = (last + random.m_random() % 3 - 1).min(0);
            if last == -16 {
                last = -15;
            }
            if let Some(y) = y.get_mut(i) {
                *y = last;
            }
        }
        Melt { start, end, y }
    }

    /// `wipe_doMelt` for one tic: whether nothing was left to do.
    pub fn step(&mut self, screen: &mut [u8]) -> bool {
        let mut done = true;
        for (column, y) in self.y.iter_mut().enumerate() {
            if *y < 0 {
                *y += 1;
                done = false;
            } else if (*y as usize) < HEIGHT {
                let from = *y as usize;
                let dy = if from < 16 { from + 1 } else { 8 };
                let to = (from + dy).min(HEIGHT);
                let mut copy = |source: &[u8], source_row: usize, row: usize| {
                    let (s, d) = (source_row * WIDTH + column * 2, row * WIDTH + column * 2);
                    screen[d..d + 2].copy_from_slice(&source[s..s + 2]);
                };
                for row in from..to {
                    copy(&self.end, row, row);
                }
                for row in to..HEIGHT {
                    copy(&self.start, row - to, row);
                }
                *y = to as i32;
                done = false;
            }
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_picture_falls_and_the_new_one_stays() {
        let start: Vec<u8> = (0..HEIGHT).flat_map(|y| [y as u8; WIDTH]).collect();
        let end = vec![255; WIDTH * HEIGHT];
        let mut random = Random::default();
        let mut melt = Melt::new(start.clone(), end.clone(), &mut random);
        // 320 numbers are gone; after 256 the sequence repeats.
        let mut other = Random::default();
        (0..WIDTH % 256).for_each(|_| _ = other.m_random());
        assert_eq!(random.m_random(), other.m_random());
        assert!(melt.y.iter().all(|y| (-15..=0).contains(y)));

        let mut screen = start;
        melt.y = [0; COLUMNS];
        melt.y[1] = -1;
        assert!(!melt.step(&mut screen));
        let rows = |s: &[u8], x: usize| [s[x], s[WIDTH + x], s[199 * WIDTH + x]];
        assert_eq!((rows(&screen, 0), rows(&screen, 3)), ([255, 0, 198], [0, 1, 199]));
        let steps = (1..99).find(|_| melt.step(&mut screen)).unwrap();
        assert!(screen == end);
        // 5 steps to row 16 and beyond, then 8 rows at a time, one step for
        // the column that waited, and one that finds nothing to do.
        assert_eq!(steps, 4 + (200 - 31_usize).div_ceil(8) + 1 + 1);
    }
}
