//! Puddle, a desktop mascot that walks, sleeps and plays on the screen.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod draw;
mod screen;
mod tray;

use std::{cell::Cell, rc::Rc};

use freya::{
    prelude::*,
    winit::{
        dpi::LogicalPosition,
        window::{WindowAttributes, WindowLevel},
    },
};
use puddle_core::MASCOT_SIZE;

use crate::{app::Puddle, screen::Screen};

fn main() {
    let screen = Rc::new(Cell::new(None));
    let found = Rc::clone(&screen);
    let window = WindowConfig::new_app(Puddle { screen })
        .with_title("puddle")
        .with_size(MASCOT_SIZE, MASCOT_SIZE)
        .with_decorations(false)
        .with_transparency(true)
        .with_background(Color::TRANSPARENT)
        .with_resizable(false)
        .with_window_attributes(move |attributes, event_loop| {
            let primary = event_loop
                .primary_monitor()
                .map(|monitor| Screen::of(&monitor));
            found.set(primary);
            let screen = primary.unwrap_or_default();
            floating(attributes).with_position(LogicalPosition::new(
                (screen.size.width - MASCOT_SIZE) / 2.0,
                (screen.size.height - MASCOT_SIZE) / 2.0,
            ))
        });
    launch(
        LaunchConfig::new()
            .with_tray(tray::icon, tray::handle)
            .with_window(window),
    );
}

fn floating(attributes: WindowAttributes) -> WindowAttributes {
    let attributes = attributes.with_window_level(WindowLevel::AlwaysOnTop);
    #[cfg(windows)]
    let attributes = {
        use freya::winit::platform::windows::WindowAttributesExtWindows;
        attributes
            .with_skip_taskbar(true)
            .with_undecorated_shadow(false)
    };
    attributes
}
