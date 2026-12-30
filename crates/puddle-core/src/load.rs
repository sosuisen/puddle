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
}
