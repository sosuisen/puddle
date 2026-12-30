use std::time::Duration;

/// Keeps the frame loop from running faster than one frame for each interval.
pub struct Pace {
    interval: Duration,
    due: Duration,
}

impl Pace {
    /// Creates a pace of one frame for each `interval`.
    #[must_use]
    pub const fn new(interval: Duration) -> Self {
        Self {
            interval,
            due: Duration::ZERO,
        }
    }

    /// Returns the time to wait before the frame that is ready at `now` may start.
    pub const fn rest(&mut self, now: Duration) -> Duration {
        let rest = self.due.saturating_sub(now);
        self.due = now.saturating_add(rest).saturating_add(self.interval);
        rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INTERVAL: Duration = Duration::from_millis(40);

    const fn ms(value: u64) -> Duration {
        Duration::from_millis(value)
    }

    // 最初のフレームは待たない。
    #[test]
    fn the_first_frame_does_not_wait() {
        let mut pace = Pace::new(INTERVAL);
        assert_eq!(pace.rest(ms(1000)), Duration::ZERO);
    }

    // 間隔より早く来たフレームは、残りの時間を待つ。
    #[test]
    fn a_frame_that_comes_early_waits_for_the_rest_of_the_interval() {
        let mut pace = Pace::new(INTERVAL);
        pace.rest(ms(1000));
        assert_eq!(pace.rest(ms(1010)), ms(30));
        assert_eq!(pace.rest(ms(1045)), ms(35));
    }

    // 遅れて来たフレームは待たず、次の間隔はそのフレームから数える。
    #[test]
    fn a_late_frame_does_not_wait_and_the_next_interval_starts_from_it() {
        let mut pace = Pace::new(INTERVAL);
        pace.rest(ms(1000));
        assert_eq!(pace.rest(ms(1500)), Duration::ZERO);
        assert_eq!(pace.rest(ms(1510)), ms(30));
    }
}
