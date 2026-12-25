//! 35 frames a second.

use std::time::Duration;

/// The length of a frame: 1/35 of a second.
pub const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 35);

/// After a longer stop (a computer that slept) the game goes on from now, and
/// does not hurry after the time that is lost.
const LOST: Duration = FRAME.saturating_mul(10);

/// How many frames of samples should wait for the sound card when one has just
/// been added. Fewer can run out, more are heard late.
pub const AHEAD: f64 = 2.5;

/// A sound card has a clock of its own, a little faster or slower than the
/// computer's. The game follows it by at most this part of its speed.
const GREATEST_CHANGE: f64 = 0.004;

/// Tells when each frame is due. Times are counted from any fixed moment.
#[derive(Debug, Default)]
pub struct Clock {
    next: Option<Duration>,
    /// How many frames of samples wait, on average.
    waiting: Option<f64>,
}

/// What to do now.
#[derive(Debug, PartialEq, Eq)]
pub struct Due {
    pub sleep: Duration,
    /// The next frame is due already, so there is no time to show this one.
    pub late: bool,
}

impl Clock {
    /// Asked before each frame. `waiting` says how many frames of samples the
    /// sound card has not played yet, if there is one.
    pub fn frame(&mut self, now: Duration, waiting: Option<f64>) -> Due {
        let due = self.next.filter(|&next| now < next + LOST).unwrap_or(now);
        let mut length = FRAME;
        if let Some(waiting) = waiting {
            // The card takes many samples at a time, so one look says little.
            let average = self.waiting.get_or_insert(waiting);
            *average += (waiting - *average) / 32.0;
            let change = (*average - AHEAD) * GREATEST_CHANGE;
            length = length.mul_f64(1.0 + change.clamp(-GREATEST_CHANGE, GREATEST_CHANGE));
        }
        self.next = Some(due + length);
        Due { sleep: due.saturating_sub(now), late: now >= due + length }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: Duration = Duration::from_secs(100);

    #[test]
    fn thirty_five_frames_are_a_second() {
        let mut clock = Clock::default();
        let mut now = START;
        // Each frame takes some time itself, not always the same.
        for i in 0..3500 {
            let due = clock.frame(now, None);
            assert!(!due.late);
            now += due.sleep + Duration::from_millis(i % 20);
        }
        let error = (now - START).as_secs_f64() - 100.0;
        assert!(error.abs() < 0.05, "{error}");
    }

    #[test]
    fn a_short_stop_is_made_up_and_a_long_one_is_not() {
        let mut clock = Clock::default();
        clock.frame(START, None);
        let mut now = START + FRAME * 5;
        let late = (0..8).filter(|_| clock.frame(now, None).late).count();
        assert_eq!(late, 4);
        now += Duration::from_secs(60);
        assert_eq!(clock.frame(now, None), Due { sleep: Duration::ZERO, late: false });
        assert!(clock.frame(now, None).sleep > FRAME / 2);
    }

    #[test]
    fn follows_a_sound_card_with_another_clock() {
        for speed in [0.999, 1.0, 1.001] {
            let mut clock = Clock::default();
            let (mut now, mut queued) = (START, AHEAD);
            for i in 0..35 * 600 {
                // The card takes 1024 of the 1260 samples of a frame at once.
                let due = clock.frame(now, Some(queued));
                let before = now;
                now += due.sleep;
                let piece = 1024.0 / 1260.0;
                let pieces = |t: Duration| {
                    ((t - START).as_secs_f64() * 35.0 * speed / piece).floor()
                };
                queued -= (pieces(now) - pieces(before)) * piece;
                assert!(i < 100 || (queued > 0.5 && queued < 4.0), "{speed} {i} {queued}");
                queued += 1.0;
            }
            let rate = 35.0 * 600.0 / (now - START).as_secs_f64();
            assert!((rate / 35.0 - speed).abs() < 0.0005, "{speed} {rate}");
        }
    }
}
