const BRIGHTNESS_THRESHOLD: f64 = 128.0;
const POLLS_TO_SWITCH: u32 = 3;

/// How the mascot behaves, by the brightness of the screen around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// On a bright background: slow, and sleeps often.
    Rest,
    /// On a dark background: fast, and looks for a bright place.
    Explore,
}

impl Mode {
    fn of(brightness: f64) -> Self {
        if brightness < BRIGHTNESS_THRESHOLD {
            Self::Explore
        } else {
            Self::Rest
        }
    }
}

pub(crate) struct ModeDetector {
    pending: Mode,
    count: u32,
}

impl ModeDetector {
    pub(crate) fn new() -> Self {
        Self {
            pending: Mode::Rest,
            count: 0,
        }
    }

    pub(crate) fn observe(&mut self, brightness: f64, current: Mode) -> Option<Mode> {
        let detected = Mode::of(brightness);
        if detected == self.pending {
            self.count += 1;
        } else {
            self.pending = detected;
            self.count = 1;
        }
        (self.count >= POLLS_TO_SWITCH && detected != current).then_some(detected)
    }
}
