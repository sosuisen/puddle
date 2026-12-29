//! The behavior of Puddle, a desktop mascot, without any window or drawing code.
//!
//! A shell creates a [`Mascot`], feeds it the time, the pointer and the screen color,
//! and draws the [`Figure`] that it returns at [`Mascot::position`].

mod alarms;
mod amoeba;
mod geometry;
mod mascot;
mod mode;
mod movement;
mod perlin;
mod pointer;
mod random;
mod sensor;
mod state;

pub use amoeba::{Curve, Ellipse, Figure, Letter, Outline, Stroke};
pub use geometry::{Point, Size};
pub use mascot::Mascot;
pub use mode::Mode;
pub use random::Random;
pub use sensor::{SampleArea, ScreenColor, luma, sample_area, sample_points};
pub use state::State;

/// The width and the height of the mascot's square, in logical pixels.
pub const MASCOT_SIZE: f64 = 120.0;
