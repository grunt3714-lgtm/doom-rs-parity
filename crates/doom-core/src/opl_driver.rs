//! Port of `opl_sdl.c` and `opl_queue.c`: the emulated FM chip, its clock in
//! microseconds, and the callbacks that wait for a point in time.

use crate::opl3::Chip;

pub const SAMPLE_RATE: u32 = 44100;
const SECOND: u64 = 1_000_000;
const MAX_QUEUE: usize = 64;

/// A binary min heap. Which of several entries for the same time comes first
/// depends on how the heap is built, so this follows the original step by step.
#[derive(Debug)]
struct Queue<T> {
    entries: Vec<(u64, T)>,
}

impl<T: Copy> Queue<T> {
    fn peek(&self) -> Option<u64> {
        self.entries.first().map(|e| e.0)
    }

    /// When the queue is full the callback is dropped, as in the original.
    fn push(&mut self, time: u64, callback: T) {
        if self.entries.len() >= MAX_QUEUE {
            return;
        }
        let mut i = self.entries.len();
        self.entries.push((time, callback));
        while i > 0 {
            let parent = (i - 1) / 2;
            if time >= self.entries[parent].0 {
                break;
            }
            self.entries[i] = self.entries[parent];
            i = parent;
        }
        self.entries[i] = (time, callback);
    }

    fn pop(&mut self) -> Option<T> {
        let last = self.entries.pop()?;
        let Some(&(_, result)) = self.entries.first() else {
            return Some(last.1);
        };
        let mut i = 0;
        loop {
            let time = |n: usize| self.entries.get(n).map(|e| e.0);
            let (left, right) = (i * 2 + 1, i * 2 + 2);
            let next = match (time(left), time(right)) {
                (Some(l), Some(r)) if l < last.0 && r < l => right,
                (Some(l), _) if l < last.0 => left,
                (_, Some(r)) if r < last.0 => right,
                _ => break,
            };
            self.entries[i] = self.entries[next];
            i = next;
        }
        self.entries[i] = last;
        Some(result)
    }
}

/// The driver. `T` says what a callback is to do.
pub struct Driver<T> {
    chip: Chip,
    queue: Queue<T>,
    /// Microseconds since the start.
    current_time: u64,
    /// How long callbacks have been paused in total. Times in the queue do not
    /// include it.
    pause_offset: u64,
    pub paused: bool,
}

impl<T: Copy> Driver<T> {
    pub fn new() -> Driver<T> {
        Driver {
            chip: Chip::new(SAMPLE_RATE),
            queue: Queue { entries: Vec::new() },
            current_time: 0,
            pause_offset: 0,
            paused: false,
        }
    }

    /// `OPL_WriteRegister`. Registers 2 to 4 are timers, which are not part of
    /// the emulated chip. They serve to detect it, which always succeeds.
    pub fn write(&mut self, register: u32, value: u32) {
        if !(2..=4).contains(&register) {
            self.chip.write_reg_buffered(register as u16, value as u8);
        }
    }

    /// Call back `us` microseconds from now.
    pub fn set_callback(&mut self, us: u64, callback: T) {
        let now = self.current_time.wrapping_sub(self.pause_offset);
        self.queue.push(now.wrapping_add(us), callback);
    }

    pub fn clear_callbacks(&mut self) {
        self.queue.entries.clear();
    }

    /// Divide all waiting times by `factor`, after a change of tempo. As in
    /// the original this forgets the pause offset, so after a pause the times
    /// can lie in the past. The heap is not put in order again.
    pub fn adjust_callbacks(&mut self, factor: f32) {
        for (time, _) in &mut self.queue.entries {
            let offset = time.wrapping_sub(self.current_time) as i64;
            let offset = (offset as f32 / factor) as i64;
            *time = self.current_time.wrapping_add(offset as u64);
        }
    }

    /// How many samples to generate before a callback is due, at most `limit`.
    pub fn samples_until_callback(&self, limit: usize) -> usize {
        match self.queue.peek() {
            Some(time) if !self.paused => {
                // For a time in the past this wraps around, to 0 when it is
                // only just past and to a huge number when it is long past.
                let samples = time
                    .wrapping_add(self.pause_offset)
                    .wrapping_sub(self.current_time)
                    .wrapping_mul(u64::from(SAMPLE_RATE))
                    .wrapping_add(SECOND - 1)
                    / SECOND;
                usize::try_from(samples).map_or(limit, |n| n.min(limit))
            }
            _ => limit,
        }
    }

    /// Add the chip's output to stereo samples and move the clock.
    pub fn generate(&mut self, buffer: &mut [i16]) {
        for frame in buffer.chunks_exact_mut(2) {
            for (b, o) in frame.iter_mut().zip(self.chip.generate_resampled()) {
                *b = b.saturating_add(o);
            }
        }
        let us = (buffer.len() / 2) as u64 * SECOND / u64::from(SAMPLE_RATE);
        self.current_time += us;
        if self.paused {
            self.pause_offset += us;
        }
    }

    /// Take the next callback whose time has come. The caller carries it out
    /// and asks again.
    pub fn due_callback(&mut self) -> Option<T> {
        let time = self.queue.peek()?.wrapping_add(self.pause_offset);
        if self.current_time < time {
            return None;
        }
        self.queue.pop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heap_order() {
        let mut q = Queue { entries: Vec::new() };
        let mut seed = 1u32;
        for i in 0..70 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            q.push(u64::from(seed >> 16) % 50, i);
        }
        assert_eq!(q.entries.len(), MAX_QUEUE);
        let mut last = 0;
        while let Some(time) = q.peek() {
            assert!(time >= last);
            last = time;
            assert!(q.pop().unwrap() < 64);
        }
        assert_eq!(q.pop(), None);
    }

    /// Entries for the same time do not come out in the order they went in.
    #[test]
    fn equal_times() {
        let mut q = Queue { entries: Vec::new() };
        for i in 0..5 {
            q.push(7, i);
        }
        let order: Vec<i32> = std::iter::from_fn(|| q.pop()).collect();
        assert_eq!(order, [0, 4, 3, 2, 1]);
    }

    #[test]
    fn callback_after_the_right_number_of_samples() {
        let mut d = Driver::new();
        d.set_callback(1000, 'a');
        assert_eq!(d.samples_until_callback(64), 45);
        assert_eq!(d.samples_until_callback(10), 10);
        d.generate(&mut [0; 88]);
        assert_eq!(d.due_callback(), None);
        assert_eq!(d.samples_until_callback(64), 1);
        // One sample is 22 us here, so 44 + 1 samples are 997 + 22 us.
        d.generate(&mut [0; 2]);
        assert_eq!(d.due_callback(), Some('a'));
        assert_eq!(d.samples_until_callback(64), 64);
    }

    #[test]
    fn a_pause_holds_callbacks() {
        let mut d = Driver::new();
        d.set_callback(1000, 'a');
        d.paused = true;
        assert_eq!(d.samples_until_callback(441), 441);
        d.generate(&mut [0; 882]);
        assert_eq!(d.due_callback(), None);
        d.paused = false;
        assert_eq!(d.samples_until_callback(441), 45);
    }

    #[test]
    fn tempo_change() {
        let mut d = Driver::new();
        d.set_callback(1000, 'a');
        d.adjust_callbacks(2.0);
        assert_eq!(d.queue.peek(), Some(500));
        // After a pause the time is taken to be in the past.
        d.paused = true;
        d.generate(&mut [0; 882]);
        d.adjust_callbacks(0.5);
        assert_eq!(d.queue.peek(), Some(10_000u64.wrapping_sub(19_000)));
    }
}
