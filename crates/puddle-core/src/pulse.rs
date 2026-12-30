#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const LIMIT: Duration = Duration::from_secs(5);

    const fn s(value: u64) -> Duration {
        Duration::from_secs(value)
    }

    const fn marks(requested: u64, redrawn: u64, ticked: u64) -> FrameMarks {
        FrameMarks {
            requested,
            redrawn,
            ticked,
        }
    }

    // フレームが進んでいる間は、何も報告されない。
    #[test]
    fn nothing_is_reported_while_frames_advance() {
        let mut watch = StallWatch::new(LIMIT);
        assert_eq!(watch.observe(s(0), marks(1, 2, 3)), None);
        assert_eq!(watch.observe(s(4), marks(4, 5, 6)), None);
        assert_eq!(watch.observe(s(8), marks(7, 8, 9)), None);
        assert_eq!(watch.observe(s(12), marks(10, 11, 12)), None);
    }
}
