use std::time::Duration;

/// A kind of work that the shell does for the frame loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    /// Reading the screen color.
    Sense,
    /// Computing one frame of the mascot.
    Step,
    /// Moving the window.
    Place,
    /// Drawing the figure.
    Draw,
}

impl Work {
    /// Every kind of work.
    pub const ALL: [Self; 4] = [Self::Sense, Self::Step, Self::Place, Self::Draw];
}

/// The time that one kind of work took in one period.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WorkLoad {
    /// The number of times that the work ran.
    pub count: u32,
    /// The sum of the times.
    pub total: Duration,
    /// The longest single time.
    pub longest: Duration,
}

/// What the frame loop did in one period.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LoadReport {
    /// The number of frames.
    pub frames: u32,
    /// The longest time between two frames.
    pub longest_gap: Duration,
    works: [WorkLoad; Work::ALL.len()],
}

impl LoadReport {
    /// Returns the time that `work` took.
    #[must_use]
    pub const fn work(&self, work: Work) -> WorkLoad {
        self.works[work as usize]
    }
}

/// Adds up the work of the frame loop and reports it once per period.
pub struct Load {
    period: Duration,
    started: Duration,
    last_frame: Option<Duration>,
    report: LoadReport,
}

impl Load {
    /// Creates a load that reports once per `period`.
    #[must_use]
    pub fn new(period: Duration) -> Self {
        Self {
            period,
            started: Duration::ZERO,
            last_frame: None,
            report: LoadReport::default(),
        }
    }

    /// Adds one run of `work` that took `time`.
    pub fn spent(&mut self, work: Work, time: Duration) {
        let load = &mut self.report.works[work as usize];
        load.count += 1;
        load.total += time;
        load.longest = load.longest.max(time);
    }

    /// Counts a frame, and returns the report of the period if the period ended.
    pub fn frame(&mut self, now: Duration) -> Option<LoadReport> {
        self.report.frames += 1;
        if let Some(last) = self.last_frame.replace(now) {
            let gap = now.saturating_sub(last);
            self.report.longest_gap = self.report.longest_gap.max(gap);
        }
        if now.saturating_sub(self.started) < self.period {
            return None;
        }
        self.started = now;
        Some(std::mem::take(&mut self.report))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PERIOD: Duration = Duration::from_secs(30);

    const fn s(value: u64) -> Duration {
        Duration::from_secs(value)
    }

    // 区切りの時間が来るたびに、その間のフレーム数が報告される。
    #[test]
    fn the_frames_of_each_period_are_reported_when_the_period_ends() {
        let mut load = Load::new(PERIOD);
        assert_eq!(load.frame(s(0)).map(|report| report.frames), None);
        assert_eq!(load.frame(s(29)).map(|report| report.frames), None);
        assert_eq!(load.frame(s(30)).map(|report| report.frames), Some(3));
        assert_eq!(load.frame(s(59)).map(|report| report.frames), None);
        assert_eq!(load.frame(s(61)).map(|report| report.frames), Some(2));
    }

    // フレームの間隔の最大が報告される。前の区切りの最後のフレームからの間隔も数える。
    #[test]
    fn the_longest_gap_between_frames_is_reported() {
        let mut load = Load::new(PERIOD);
        load.frame(s(1));
        load.frame(s(4));
        load.frame(s(6));
        let first = load.frame(s(30)).expect("the period ended");
        assert_eq!(first.longest_gap, s(24));
        load.frame(s(37));
        let second = load.frame(s(60)).expect("the period ended");
        assert_eq!(second.longest_gap, s(23));
    }

    const fn ms(value: u64) -> Duration {
        Duration::from_millis(value)
    }

    // 処理の種類ごとに、回数、合計の時間、最大の時間が報告される。
    #[test]
    fn the_count_the_total_and_the_longest_time_are_reported_for_each_work() {
        let mut load = Load::new(PERIOD);
        load.spent(Work::Sense, ms(3));
        load.spent(Work::Draw, ms(1));
        load.spent(Work::Sense, ms(40));
        load.spent(Work::Sense, ms(2));
        let report = load.frame(s(30)).expect("the period ended");
        assert_eq!(
            report.work(Work::Sense),
            WorkLoad {
                count: 3,
                total: ms(45),
                longest: ms(40),
            }
        );
        assert_eq!(
            report.work(Work::Draw),
            WorkLoad {
                count: 1,
                total: ms(1),
                longest: ms(1),
            }
        );
        assert_eq!(report.work(Work::Place), WorkLoad::default());
    }
}
