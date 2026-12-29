/// What the mascot is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Staying in place.
    Idle,
    /// Moving to a destination.
    Walking,
    /// Sleeping.
    Sleeping,
    /// Getting up after sleep.
    Waking,
    /// Startled by a click.
    Surprised,
    /// Being petted.
    Happy,
    /// Being carried by the mouse.
    Dragged,
    /// Landing after a drag.
    Dropped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Event {
    StartWalking,
    Arrive,
    SleepTimeout,
    Click,
    WakeComplete,
    FleeStart,
    Pet,
    PetEnd,
    DragStart,
    DragEnd,
    DropAnimEnd,
}

impl State {
    pub(crate) fn after(self, event: Event) -> Option<Self> {
        use Event::{
            Arrive, Click, DragEnd, DragStart, DropAnimEnd, FleeStart, Pet, PetEnd, SleepTimeout,
            StartWalking, WakeComplete,
        };
        match (self, event) {
            (Self::Idle, StartWalking) | (Self::Surprised, FleeStart) => Some(Self::Walking),
            (Self::Walking, Arrive)
            | (Self::Waking, WakeComplete)
            | (Self::Happy, PetEnd)
            | (Self::Dropped, DropAnimEnd) => Some(Self::Idle),
            (Self::Sleeping, Click) => Some(Self::Waking),
            (Self::Idle | Self::Walking | Self::Happy, Click) => Some(Self::Surprised),
            (Self::Idle | Self::Walking, Pet) => Some(Self::Happy),
            (Self::Idle | Self::Walking | Self::Surprised | Self::Happy, DragStart) => {
                Some(Self::Dragged)
            }
            (Self::Dragged, DragEnd) => Some(Self::Dropped),
            (Self::Sleeping | Self::Waking, _) => None,
            (_, SleepTimeout) => Some(Self::Sleeping),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Event::*, State::*, *};

    const STATES: [State; 8] = [
        Idle, Walking, Sleeping, Waking, Surprised, Happy, Dragged, Dropped,
    ];
    const EVENTS: [Event; 11] = [
        StartWalking,
        Arrive,
        SleepTimeout,
        Click,
        WakeComplete,
        FleeStart,
        Pet,
        PetEnd,
        DragStart,
        DragEnd,
        DropAnimEnd,
    ];

    // 状態とイベントのすべての組が、遷移表のとおりに遷移する。表にない組は遷移しない。
    #[test]
    fn every_pair_of_state_and_event_follows_the_transition_table() {
        let table = [
            (Idle, StartWalking, Walking),
            (Idle, SleepTimeout, Sleeping),
            (Idle, Pet, Happy),
            (Idle, DragStart, Dragged),
            (Idle, Click, Surprised),
            (Walking, Arrive, Idle),
            (Walking, Pet, Happy),
            (Walking, DragStart, Dragged),
            (Walking, SleepTimeout, Sleeping),
            (Walking, Click, Surprised),
            (Sleeping, Click, Waking),
            (Waking, WakeComplete, Idle),
            (Surprised, FleeStart, Walking),
            (Surprised, DragStart, Dragged),
            (Surprised, SleepTimeout, Sleeping),
            (Happy, PetEnd, Idle),
            (Happy, DragStart, Dragged),
            (Happy, SleepTimeout, Sleeping),
            (Happy, Click, Surprised),
            (Dragged, DragEnd, Dropped),
            (Dragged, SleepTimeout, Sleeping),
            (Dropped, DropAnimEnd, Idle),
            (Dropped, SleepTimeout, Sleeping),
        ];
        for state in STATES {
            for event in EVENTS {
                let expected = table
                    .iter()
                    .find(|(from, on, _)| *from == state && *on == event)
                    .map(|(_, _, to)| *to);
                assert_eq!(state.after(event), expected, "{state:?} on {event:?}");
            }
        }
    }
}
