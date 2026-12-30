use std::time::Duration;

/// The order of the last steps of the frame loop.
///
/// Each field holds a number from one shared counter that grows with every step.
/// A larger number means a later step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FrameMarks {
    /// The last time that the loop asked for a redraw.
    pub requested: u64,
    /// The last time that the window was redrawn.
    pub redrawn: u64,
    /// The last time that the loop received a tick.
    pub ticked: u64,
}

/// A change in the health of the frame loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pulse {}

/// Watches the frame loop from outside and tells when it stops.
pub struct StallWatch {}

impl StallWatch {
    /// Creates a watch that reports a stall when no step happens for `limit`.
    #[must_use]
    pub const fn new(_limit: Duration) -> Self {
        Self {}
    }

    /// Returns the change in the health of the loop, if there is one.
    pub const fn observe(&mut self, _now: Duration, _marks: FrameMarks) -> Option<Pulse> {
        None
    }
}

#[cfg(test)]
mod tests {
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

    // フレームが上限の時間進まないと、停止が1回だけ報告される。
    #[test]
    fn a_stall_is_reported_once_when_no_step_happens_for_the_limit() {
        let mut watch = StallWatch::new(LIMIT);
        assert_eq!(watch.observe(s(0), marks(1, 2, 3)), None);
        assert_eq!(watch.observe(s(4), marks(1, 2, 3)), None);
        assert!(matches!(
            watch.observe(s(5), marks(1, 2, 3)),
            Some(Pulse::Stalled { .. })
        ));
        assert_eq!(watch.observe(s(60), marks(1, 2, 3)), None);
    }
}
