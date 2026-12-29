use freya::winit::monitor::MonitorHandle;
use puddle_core::{Point, ScreenColor, Size};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Screen {
    pub(crate) size: Size,
    pub(crate) scale: f64,
}

impl Default for Screen {
    fn default() -> Self {
        Self {
            size: Size::new(1920.0, 1080.0),
            scale: 1.0,
        }
    }
}

impl Screen {
    pub(crate) fn of(monitor: &MonitorHandle) -> Self {
        let scale = monitor.scale_factor();
        let size = monitor.size().to_logical::<f64>(scale);
        Self {
            size: Size::new(size.width, size.height),
            scale,
        }
    }
}

#[cfg(windows)]
mod os {
    use puddle_core::{Point, ScreenColor, luma, sample_points};
    use windows::Win32::{
        Foundation::POINT,
        Graphics::Gdi::{CLR_INVALID, GetDC, GetPixel, HDC, ReleaseDC},
        UI::WindowsAndMessaging::GetCursorPos,
    };

    const UNREADABLE_BRIGHTNESS: f64 = 128.0;

    pub(super) fn cursor(scale: f64) -> Option<Point> {
        let mut point = POINT::default();
        unsafe { GetCursorPos(&raw mut point) }.ok()?;
        Some(Point::new(
            f64::from(point.x) / scale,
            f64::from(point.y) / scale,
        ))
    }

    pub(super) fn color_around(position: Point, scale: f64) -> ScreenColor {
        let screen = unsafe { GetDC(None) };
        let [top, right, bottom, left] =
            sample_points(position, scale).map(|(x, y)| brightness(screen, x, y));
        unsafe { ReleaseDC(None, screen) };
        ScreenColor {
            top,
            right,
            bottom,
            left,
        }
    }

    fn brightness(screen: HDC, x: i32, y: i32) -> f64 {
        let color = unsafe { GetPixel(screen, x, y) };
        if color.0 == CLR_INVALID {
            return UNREADABLE_BRIGHTNESS;
        }
        let [red, green, blue, _] = color.0.to_le_bytes();
        luma(red, green, blue)
    }
}

#[cfg(not(windows))]
mod os {
    use puddle_core::{Point, ScreenColor};

    const ASSUMED_BRIGHTNESS: f64 = 200.0;

    pub(super) fn cursor(_scale: f64) -> Option<Point> {
        None
    }

    pub(super) fn color_around(_position: Point, _scale: f64) -> ScreenColor {
        ScreenColor::uniform(ASSUMED_BRIGHTNESS)
    }
}

pub(crate) fn cursor(scale: f64) -> Option<Point> {
    os::cursor(scale)
}

pub(crate) fn color_around(position: Point, scale: f64) -> ScreenColor {
    os::color_around(position, scale)
}
