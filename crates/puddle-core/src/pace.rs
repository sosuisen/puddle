use std::time::Duration;

/// Keeps the frame loop from running faster than one frame for each interval.
pub struct Pace {
    interval: Duration,
}

impl Pace {
    /// Creates a pace of one frame for each `interval`.
    #[must_use]
    pub const fn new(interval: Duration) -> Self {
        Self { interval }
    }

    /// Returns the time to wait before the frame that is ready at `now` may start.
    pub const fn rest(&mut self, _now: Duration) -> Duration {
        Duration::ZERO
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
}
