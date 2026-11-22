/// Cmd_panse's priority-one Task_PanFromInitialToTarget. The final write uses
/// the exact target, including when the increment overshoots it.
pub(super) struct Slide {
    initial: i16,
    current: i16,
    target: i16,
    increment: i16,
    interval: u8,
    counter: u8,
}

impl Slide {
    pub fn new(initial: i16, target: i16, increment: i16, interval: u8) -> Self {
        Self { initial, current: initial, target, increment, interval, counter: 0 }
    }

    pub fn step(&mut self) -> (bool, Option<i8>) {
        if self.counter < self.interval {
            self.counter += 1;
            return (true, None);
        }
        self.counter = 0;
        self.current = self.current.wrapping_add(self.increment);
        let done = self.increment == 0 || if self.initial < self.target {
            self.current >= self.target
        } else {
            self.current <= self.target
        };
        (!done, Some(if done { self.target } else { self.current } as i8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surf_pan_matches_the_64_retail_task_updates_in_each_direction() {
        for (start, target, increment) in [(-64, 63, 2), (63, -64, -2)] {
            let mut task = Slide::new(start, target, increment, 0);
            for i in 1..64 {
                assert_eq!(task.step(), (true, Some((start + i * increment) as i8)));
            }
            assert_eq!(task.step(), (false, Some(target as i8)));
        }
        let mut still = Slide::new(7, 7, 0, 2);
        assert_eq!(still.step(), (true, None));
        assert_eq!(still.step(), (true, None));
        assert_eq!(still.step(), (false, Some(7)));
    }
}
