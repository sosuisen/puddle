use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Alarm {
    Idle,
    Surprise,
    Drop,
    Waking,
    RestWake,
    Fatigue,
    HappyLeave,
}

const ALL: [Alarm; 7] = [
    Alarm::Idle,
    Alarm::Surprise,
    Alarm::Drop,
    Alarm::Waking,
    Alarm::RestWake,
    Alarm::Fatigue,
    Alarm::HappyLeave,
];

const ENDED_BY_TRANSITION: [Alarm; 5] = [
    Alarm::Idle,
    Alarm::Surprise,
    Alarm::Drop,
    Alarm::Waking,
    Alarm::RestWake,
];

#[derive(Default)]
pub(crate) struct Alarms {
    due: [Option<Duration>; ALL.len()],
}

impl Alarms {
    pub(crate) fn set(&mut self, alarm: Alarm, at: Duration) {
        self.due[alarm as usize] = Some(at);
    }

    pub(crate) fn set_unless_waiting(&mut self, alarm: Alarm, at: Duration) {
        self.due[alarm as usize].get_or_insert(at);
    }

    pub(crate) fn clear(&mut self, alarm: Alarm) {
        self.due[alarm as usize] = None;
    }

    pub(crate) fn clear_on_transition(&mut self) {
        for alarm in ENDED_BY_TRANSITION {
            self.clear(alarm);
        }
    }

    pub(crate) fn pop_due(&mut self, now: Duration) -> Option<(Alarm, Duration)> {
        let (alarm, at) = ALL
            .into_iter()
            .filter_map(|alarm| self.due[alarm as usize].map(|at| (alarm, at)))
            .filter(|(_, at)| *at <= now)
            .min_by_key(|(_, at)| *at)?;
        self.clear(alarm);
        Some((alarm, at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(value: u64) -> Duration {
        Duration::from_millis(value)
    }

    // 時刻が来たタイマーだけが、早い順に1回ずつ取り出される。
    #[test]
    fn due_alarms_pop_once_in_time_order() {
        let mut alarms = Alarms::default();
        alarms.set(Alarm::Fatigue, ms(300));
        alarms.set(Alarm::Idle, ms(100));
        alarms.set(Alarm::Drop, ms(301));
        assert_eq!(alarms.pop_due(ms(99)), None);
        assert_eq!(alarms.pop_due(ms(300)), Some((Alarm::Idle, ms(100))));
        assert_eq!(alarms.pop_due(ms(300)), Some((Alarm::Fatigue, ms(300))));
        assert_eq!(alarms.pop_due(ms(300)), None);
    }

    // 状態が変わると、疲労と「なで終わり」以外のタイマーが止まる。
    #[test]
    fn a_transition_stops_all_alarms_but_fatigue_and_happy_leave() {
        let mut alarms = Alarms::default();
        for alarm in ALL {
            alarms.set(alarm, ms(1));
        }
        alarms.clear_on_transition();
        assert_eq!(alarms.pop_due(ms(1)).map(|due| due.0), Some(Alarm::Fatigue));
        assert_eq!(
            alarms.pop_due(ms(1)).map(|due| due.0),
            Some(Alarm::HappyLeave)
        );
        assert_eq!(alarms.pop_due(ms(1)), None);
    }

    // 待っているタイマーは、後からの設定で延びない。
    #[test]
    fn a_waiting_alarm_keeps_its_first_time() {
        let mut alarms = Alarms::default();
        alarms.set_unless_waiting(Alarm::HappyLeave, ms(10));
        alarms.set_unless_waiting(Alarm::HappyLeave, ms(50));
        assert_eq!(alarms.pop_due(ms(10)), Some((Alarm::HappyLeave, ms(10))));
        alarms.set_unless_waiting(Alarm::HappyLeave, ms(50));
        assert_eq!(alarms.pop_due(ms(49)), None);
        assert_eq!(alarms.pop_due(ms(50)), Some((Alarm::HappyLeave, ms(50))));
    }
}
