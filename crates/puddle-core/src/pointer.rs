use std::time::Duration;

use crate::{geometry::Point, state::Event};

const HOVER_TIME: Duration = Duration::from_secs(1);
const FAST_SPEED: f64 = 500.0;
const DRAG_THRESHOLD: f64 = 5.0;

#[derive(Default)]
pub(crate) struct Pointer {
    dragging: bool,
    hover_start: Option<Duration>,
    press: Option<Point>,
    last_position: Point,
    last_time: Duration,
    speed: f64,
}

impl Pointer {
    pub(crate) fn is_dragging(&self) -> bool {
        self.dragging
    }

    pub(crate) fn last_position(&self) -> Point {
        self.last_position
    }

    pub(crate) fn enter(&mut self, now: Duration, at: Point) -> bool {
        if self.dragging {
            return false;
        }
        self.hover_start = Some(now);
        self.last_position = at;
        self.last_time = now;
        true
    }

    pub(crate) fn hover(&mut self, now: Duration, at: Point) -> Option<Event> {
        let seconds = now.saturating_sub(self.last_time).as_secs_f64();
        if seconds > 0.0 {
            self.speed = self.last_position.distance_to(at) / seconds;
        }
        self.last_position = at;
        self.last_time = now;
        if self.speed >= FAST_SPEED {
            self.hover_start = None;
            return None;
        }
        self.hover_start
            .is_some_and(|start| now.saturating_sub(start) >= HOVER_TIME)
            .then_some(Event::Pet)
    }

    pub(crate) fn leave(&mut self) -> bool {
        if self.dragging {
            return false;
        }
        self.hover_start = None;
        true
    }

    pub(crate) fn press(&mut self, at: Point) {
        self.press = Some(at);
        self.hover_start = None;
    }

    pub(crate) fn drag(&mut self, at: Point) -> Option<Event> {
        let press = self.press?;
        if self.dragging || press.distance_to(at) <= DRAG_THRESHOLD {
            return None;
        }
        self.dragging = true;
        Some(Event::DragStart)
    }

    pub(crate) fn release(&mut self) -> Option<Event> {
        let pressed = self.press.take().is_some();
        if self.dragging {
            self.dragging = false;
            Some(Event::DragEnd)
        } else {
            pressed.then_some(Event::Click)
        }
    }
}
