use std::time::Duration;

use crate::{
    MASCOT_SIZE,
    alarms::{Alarm, Alarms},
    amoeba::{Amoeba, Figure, Pose},
    geometry::{Point, Size},
    mode::{Mode, ModeDetector},
    movement::Movement,
    pointer::Pointer,
    random::Random,
    sensor::ScreenColor,
    state::{Event, State},
};

const IDLE_REST: (Duration, Duration) = (Duration::from_secs(3), Duration::from_secs(15));
const IDLE_EXPLORE: (Duration, Duration) = (Duration::from_secs(1), Duration::from_secs(3));
const SLEEP_TIMEOUT: Duration = Duration::from_secs(30);
const REST_WAKE_TIMEOUT: Duration = Duration::from_secs(180);
const EXPLORE_FATIGUE_TIMEOUT: Duration = Duration::from_secs(180);
const SURPRISE_DURATION: Duration = Duration::from_millis(750);
const DROP_DURATION: Duration = Duration::from_millis(400);
const WAKING_BODY_DURATION: Duration = Duration::from_millis(1200);
const WAKING_DURATION: Duration = Duration::from_millis(1900);
const HAPPY_LEAVE_DELAY: Duration = Duration::from_secs(2);
const EXPLORE_SPEED: f64 = 1.5;
const REST_SPEED: f64 = 0.6;
const REVERSE_CHANCE: f64 = 0.5;
const TICKS_PER_SECOND: f64 = 60.0;
const SLEEPING_TICK_RATE: f64 = 1.0 / 3.0;
const INITIAL_BRIGHTNESS: f64 = 200.0;

/// The mascot: its state, its place on the screen and its shape.
///
/// Every `now` is the time since the mascot was created. Every point is in logical pixels
/// of the screen.
pub struct Mascot<R> {
    random: R,
    state: State,
    mode: Mode,
    movement: Movement,
    amoeba: Amoeba,
    pointer: Pointer,
    alarms: Alarms,
    detector: ModeDetector,
    surroundings: ScreenColor,
    sleep_accumulated: Duration,
    sleep_last_tick: Duration,
    sleep_paused: bool,
    waking_start: Duration,
    drop_start: Duration,
    last_frame: Duration,
}

impl<R: Random> Mascot<R> {
    /// Creates a mascot that stays at the center of a screen of the size `screen`.
    pub fn new(screen: Size, mut random: R) -> Self {
        let amoeba_seed = seed(&mut random);
        let movement_seed = seed(&mut random);
        let mut mascot = Self {
            random,
            state: State::Idle,
            mode: Mode::Rest,
            movement: Movement::new(screen, movement_seed),
            amoeba: Amoeba::new(amoeba_seed),
            pointer: Pointer::default(),
            alarms: Alarms::default(),
            detector: ModeDetector::new(),
            surroundings: ScreenColor::uniform(INITIAL_BRIGHTNESS),
            sleep_accumulated: Duration::ZERO,
            sleep_last_tick: Duration::ZERO,
            sleep_paused: false,
            waking_start: Duration::ZERO,
            drop_start: Duration::ZERO,
            last_frame: Duration::ZERO,
        };
        mascot.rest_before_walking(Duration::ZERO);
        mascot
    }

    /// Returns the state.
    pub fn state(&self) -> State {
        self.state
    }

    /// Returns the mode.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// Returns the top left corner of the mascot's square.
    pub fn position(&self) -> Point {
        self.movement.position()
    }

    /// Returns the figure to draw at `now`, after moving the mascot up to that time.
    pub fn frame(&mut self, now: Duration) -> Figure {
        while let Some((alarm, at)) = self.alarms.pop_due(now) {
            self.ring(alarm, at);
        }
        let seconds = now.saturating_sub(self.last_frame).as_secs_f64();
        self.last_frame = now;
        if self.state == State::Walking {
            self.movement.update(seconds);
            if self.movement.has_arrived() {
                self.trigger(Event::Arrive, now);
            }
        }
        let rate = if self.state == State::Sleeping {
            SLEEPING_TICK_RATE
        } else {
            1.0
        };
        self.amoeba.advance(seconds * TICKS_PER_SECOND * rate);
        self.amoeba.figure(&self.pose(now))
    }

    /// Takes in the screen color around the mascot. The shell calls this every 500ms.
    pub fn sense(&mut self, now: Duration, color: ScreenColor) {
        self.surroundings = color;
        if let Some(mode) = self.detector.observe(color.brightness(), self.mode) {
            self.switch_mode(mode, now);
        }
        self.tick_sleep(now);
    }

    /// Tells the mascot that the size of the screen changed.
    pub fn set_screen_size(&mut self, screen: Size) {
        self.movement.set_screen(screen);
    }

    /// Tells the mascot that the pointer came over it.
    pub fn pointer_entered(&mut self, now: Duration, at: Point) {
        if self.pointer.enter(now, at) {
            self.sleep_paused = true;
            self.reset_sleep(now);
        }
    }

    /// Tells the mascot that the pointer moved over it.
    pub fn pointer_moved(&mut self, now: Duration, at: Point) {
        if let Some(event) = self.pointer.hover(now, at) {
            self.trigger(event, now);
        }
    }

    /// Tells the mascot that the pointer went away from it.
    pub fn pointer_left(&mut self, now: Duration) {
        if !self.pointer.leave() {
            return;
        }
        if self.state == State::Happy {
            self.alarms
                .set_unless_waiting(Alarm::HappyLeave, now + HAPPY_LEAVE_DELAY);
        }
        self.sleep_paused = false;
        self.sleep_last_tick = now;
    }

    /// Tells the mascot that the mouse button went down on it.
    pub fn pointer_pressed(&mut self, at: Point) {
        self.pointer.press(at);
    }

    /// Tells the mascot that the pointer moved anywhere on the screen.
    ///
    /// A pressed pointer that moves far enough starts a drag, and a drag carries the mascot.
    pub fn pointer_dragged(&mut self, now: Duration, at: Point) {
        if let Some(event) = self.pointer.drag(at) {
            self.trigger(event, now);
        }
        if self.pointer.is_dragging() {
            self.movement
                .move_to(at.offset(-MASCOT_SIZE / 2.0, -MASCOT_SIZE / 2.0));
        }
    }

    /// Tells the mascot that the mouse button went up. This ends a drag or makes a click.
    pub fn pointer_released(&mut self, now: Duration) {
        if let Some(event) = self.pointer.release() {
            self.trigger(event, now);
        }
    }

    /// Puts the mascot to sleep at once.
    pub fn force_sleep(&mut self, now: Duration) {
        self.trigger(Event::SleepTimeout, now);
    }

    fn ring(&mut self, alarm: Alarm, at: Duration) {
        let event = match alarm {
            Alarm::Idle => Event::StartWalking,
            Alarm::Surprise => Event::FleeStart,
            Alarm::Drop => Event::DropAnimEnd,
            Alarm::Waking => Event::WakeComplete,
            Alarm::RestWake => Event::Click,
            Alarm::Fatigue => Event::SleepTimeout,
            Alarm::HappyLeave => Event::PetEnd,
        };
        self.trigger(event, at);
    }

    fn trigger(&mut self, event: Event, now: Duration) {
        let Some(next) = self.state.after(event) else {
            return;
        };
        let previous = self.state;
        self.state = next;
        self.alarms.clear_on_transition();
        self.enter(next, previous, now);
    }

    fn enter(&mut self, state: State, previous: State, now: Duration) {
        match state {
            State::Idle => {
                self.amoeba.set_noise(8.0, 1.0);
                self.rest_before_walking(now);
                if self.mode == Mode::Explore && previous == State::Waking {
                    self.alarms
                        .set(Alarm::Fatigue, now + EXPLORE_FATIGUE_TIMEOUT);
                }
            }
            State::Walking => {
                self.amoeba.set_noise(10.0, 1.5);
                self.choose_destination(previous);
            }
            State::Sleeping => {
                self.amoeba.set_noise(6.0, 0.4);
                self.alarms.clear(Alarm::Fatigue);
                if self.mode == Mode::Rest {
                    self.alarms.set(Alarm::RestWake, now + REST_WAKE_TIMEOUT);
                }
            }
            State::Surprised => {
                self.amoeba.set_noise(15.0, 3.0);
                self.alarms.set(Alarm::Surprise, now + SURPRISE_DURATION);
            }
            State::Waking => {
                self.waking_start = now;
                self.amoeba.set_noise(6.0, 0.4);
                self.reset_sleep(now);
                self.alarms.set(Alarm::Waking, now + WAKING_DURATION);
            }
            State::Happy => self.amoeba.set_noise(6.0, 1.2),
            State::Dragged => self.amoeba.set_noise(15.0, 3.0),
            State::Dropped => {
                self.drop_start = now;
                self.alarms.set(Alarm::Drop, now + DROP_DURATION);
            }
        }
    }

    fn choose_destination(&mut self, previous: State) {
        if previous == State::Surprised {
            self.movement.flee_from(self.pointer.last_position());
        } else if self.mode == Mode::Explore {
            self.movement
                .pick_destination_toward_light(&self.surroundings, &mut self.random);
        } else {
            self.movement.pick_destination(&mut self.random);
        }
    }

    fn rest_before_walking(&mut self, now: Duration) {
        let (shortest, longest) = match self.mode {
            Mode::Rest => IDLE_REST,
            Mode::Explore => IDLE_EXPLORE,
        };
        let delay = shortest + (longest - shortest).mul_f64(self.random.unit());
        self.alarms.set(Alarm::Idle, now + delay);
    }

    fn switch_mode(&mut self, mode: Mode, now: Duration) {
        self.mode = mode;
        match mode {
            Mode::Explore => {
                self.alarms
                    .set(Alarm::Fatigue, now + EXPLORE_FATIGUE_TIMEOUT);
                self.movement.set_speed_multiplier(EXPLORE_SPEED);
                if self.state == State::Sleeping {
                    self.trigger(Event::Click, now);
                }
                if self.random.unit() < REVERSE_CHANCE && self.state == State::Walking {
                    self.movement.reverse();
                }
            }
            Mode::Rest => {
                self.alarms.clear(Alarm::Fatigue);
                self.movement.set_speed_multiplier(REST_SPEED);
                self.sleep_last_tick = now;
            }
        }
    }

    fn reset_sleep(&mut self, now: Duration) {
        self.sleep_accumulated = Duration::ZERO;
        self.sleep_last_tick = now;
    }

    fn tick_sleep(&mut self, now: Duration) {
        if self.sleep_paused
            || self.mode != Mode::Rest
            || matches!(self.state, State::Sleeping | State::Waking)
        {
            return;
        }
        self.sleep_accumulated += now.saturating_sub(self.sleep_last_tick);
        self.sleep_last_tick = now;
        if self.sleep_accumulated >= SLEEP_TIMEOUT {
            self.sleep_accumulated = Duration::ZERO;
            self.trigger(Event::SleepTimeout, now);
        }
    }

    fn pose(&self, now: Duration) -> Pose {
        let (scale_x, scale_y) = self.scale(now);
        Pose {
            state: self.state,
            scale_x,
            scale_y,
            gaze: self.gaze(),
            waking_progress: progress(now, self.waking_start, WAKING_DURATION),
        }
    }

    fn scale(&self, now: Duration) -> (f64, f64) {
        match self.state {
            State::Dragged => (0.6, 0.8),
            State::Sleeping => {
                let breath = self.amoeba.breath();
                (1.4 - breath * 0.2, 0.4 + breath * 0.25)
            }
            State::Waking => {
                let restore =
                    (progress(now, self.waking_start, WAKING_BODY_DURATION) - 0.5).max(0.0) * 2.0;
                (1.3 - restore * 0.3, 0.5 + restore * 0.5)
            }
            State::Dropped => {
                let landed = progress(now, self.drop_start, DROP_DURATION);
                (1.0 + (1.0 - landed) * 0.3, 0.6 + landed * 0.4)
            }
            State::Idle | State::Walking | State::Surprised | State::Happy => (1.0, 1.0),
        }
    }

    fn gaze(&self) -> (f64, f64) {
        let position = self.movement.position();
        match self.movement.destination() {
            Some(destination)
                if self.state == State::Walking && position.distance_to(destination) > 1.0 =>
            {
                let distance = position.distance_to(destination);
                (
                    (destination.x - position.x) / distance,
                    (destination.y - position.y) / distance,
                )
            }
            _ => (0.0, 0.0),
        }
    }
}

fn seed(random: &mut impl Random) -> u32 {
    (random.unit() * f64::from(u32::MAX)) as u32
}

fn progress(now: Duration, start: Duration, length: Duration) -> f64 {
    (now.saturating_sub(start).as_secs_f64() / length.as_secs_f64()).min(1.0)
}

#[cfg(test)]
mod tests;
