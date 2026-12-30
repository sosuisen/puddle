use std::time::Duration;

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
