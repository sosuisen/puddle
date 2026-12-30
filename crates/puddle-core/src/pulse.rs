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

/// The step of the frame loop that did not follow the step before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrokenLink {
    /// The loop asked for a redraw, and the redraw did not come.
    Redraw,
    /// The window was redrawn, and the tick did not reach the loop.
    Tick,
    /// The tick reached the loop, and the loop did not ask for the next redraw.
    Loop,
}

impl FrameMarks {
    const fn broken_link(self) -> BrokenLink {
        if self.requested > self.redrawn {
            BrokenLink::Redraw
        } else if self.redrawn > self.ticked {
            BrokenLink::Tick
        } else {
            BrokenLink::Loop
        }
    }
}

/// A change in the health of the frame loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pulse {
    /// No step of the loop happened for the limit.
    Stalled {
        /// The step that did not come.
        link: BrokenLink,
        /// The marks at the time of the stall.
        marks: FrameMarks,
    },
    /// The limit passed again while the loop still stood still.
    StillStalled {
        /// The step that still did not come.
        link: BrokenLink,
    },
    /// A step of the loop happened after a stall.
    Resumed {
        /// The time for which the loop stood still.
        after: Duration,
    },
}

/// Watches the frame loop from outside and tells when it stops.
pub struct StallWatch {
    limit: Duration,
    marks: FrameMarks,
    moved_at: Duration,
    reported_at: Option<Duration>,
}

impl StallWatch {
    /// Creates a watch that reports a stall when no step happens for `limit`.
    #[must_use]
    pub fn new(limit: Duration) -> Self {
        Self {
            limit,
            marks: FrameMarks::default(),
            moved_at: Duration::ZERO,
            reported_at: None,
        }
    }

    /// Returns the change in the health of the loop, if there is one.
    pub fn observe(&mut self, now: Duration, marks: FrameMarks) -> Option<Pulse> {
        if marks != self.marks {
            let after = now.saturating_sub(self.moved_at);
            self.marks = marks;
            self.moved_at = now;
            return self.reported_at.take().map(|_| Pulse::Resumed { after });
        }
        let waited_since = self.reported_at.unwrap_or(self.moved_at);
        if now.saturating_sub(waited_since) < self.limit {
            return None;
        }
        let link = marks.broken_link();
        Some(match self.reported_at.replace(now) {
            None => Pulse::Stalled { link, marks },
            Some(_) => Pulse::StillStalled { link },
        })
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
        assert_eq!(watch.observe(s(9), marks(1, 2, 3)), None);
    }

    fn broken_link_at_a_stall(marks: FrameMarks) -> BrokenLink {
        let mut watch = StallWatch::new(LIMIT);
        watch.observe(s(0), marks);
        match watch.observe(LIMIT, marks) {
            Some(Pulse::Stalled { link, .. }) => link,
            other => panic!("expected a stall, got {other:?}"),
        }
    }

    // 頼んだ再描画がまだ行われていないとき、切れた場所は再描画である。
    #[test]
    fn the_broken_link_is_the_redraw_when_a_request_has_no_redraw_after_it() {
        assert_eq!(broken_link_at_a_stall(marks(4, 2, 3)), BrokenLink::Redraw);
    }

    // 再描画のあとにティックが届いていないとき、切れた場所はティックである。
    #[test]
    fn the_broken_link_is_the_tick_when_a_redraw_has_no_tick_after_it() {
        assert_eq!(broken_link_at_a_stall(marks(4, 5, 3)), BrokenLink::Tick);
    }

    // ティックのあとに再描画を頼んでいないとき、切れた場所はループである。
    #[test]
    fn the_broken_link_is_the_loop_when_a_tick_has_no_request_after_it() {
        assert_eq!(broken_link_at_a_stall(marks(4, 5, 6)), BrokenLink::Loop);
    }

    // ループがまだ1回も再描画を頼んでいないとき、切れた場所はループである。
    #[test]
    fn the_broken_link_is_the_loop_when_it_never_asked_for_a_redraw() {
        assert_eq!(broken_link_at_a_stall(marks(0, 0, 0)), BrokenLink::Loop);
    }

    // 停止が続く間は、上限の時間ごとに、停止が続いていることが報告される。
    #[test]
    fn a_lasting_stall_is_reported_again_each_time_the_limit_passes() {
        let mut watch = StallWatch::new(LIMIT);
        watch.observe(s(0), marks(4, 2, 3));
        watch.observe(s(5), marks(4, 2, 3));
        assert_eq!(watch.observe(s(9), marks(4, 2, 3)), None);
        assert_eq!(
            watch.observe(s(10), marks(4, 2, 3)),
            Some(Pulse::StillStalled {
                link: BrokenLink::Redraw
            })
        );
        assert_eq!(watch.observe(s(14), marks(4, 2, 3)), None);
        assert_eq!(
            watch.observe(s(15), marks(4, 2, 3)),
            Some(Pulse::StillStalled {
                link: BrokenLink::Redraw
            })
        );
    }

    // 停止のあとにフレームが進むと、再開が1回報告される。
    #[test]
    fn a_resume_is_reported_once_when_a_step_happens_after_a_stall() {
        let mut watch = StallWatch::new(LIMIT);
        watch.observe(s(0), marks(1, 2, 3));
        watch.observe(s(5), marks(1, 2, 3));
        assert_eq!(
            watch.observe(s(42), marks(4, 2, 3)),
            Some(Pulse::Resumed { after: s(42) })
        );
        assert_eq!(watch.observe(s(43), marks(4, 5, 6)), None);
    }
}
