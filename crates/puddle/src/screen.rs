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
    use puddle_core::{Point, SampleArea, ScreenColor, luma, sample_area};
    use windows::Win32::{
        Foundation::POINT,
        Graphics::Gdi::{
            BitBlt, CLR_INVALID, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC,
            DeleteObject, GetDC, GetPixel, HBITMAP, HDC, HGDIOBJ, MONITOR_DEFAULTTONULL,
            MonitorFromPoint, ReleaseDC, SRCCOPY, SelectObject,
        },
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
        let area = sample_area(position, scale);
        let [top, right, bottom, left] =
            Snapshot::take(&area).map_or([UNREADABLE_BRIGHTNESS; 4], |snapshot| {
                area.points.map(|(x, y)| {
                    if is_on_a_monitor(area.left + x, area.top + y) {
                        snapshot.brightness(x, y)
                    } else {
                        UNREADABLE_BRIGHTNESS
                    }
                })
            });
        ScreenColor {
            top,
            right,
            bottom,
            left,
        }
    }

    fn is_on_a_monitor(x: i32, y: i32) -> bool {
        !unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL) }.is_invalid()
    }

    struct Snapshot {
        memory: HDC,
        bitmap: HBITMAP,
        previous: HGDIOBJ,
    }

    impl Snapshot {
        fn take(area: &SampleArea) -> Option<Self> {
            let screen = unsafe { GetDC(None) };
            let snapshot = unsafe {
                let memory = CreateCompatibleDC(Some(screen));
                let bitmap = CreateCompatibleBitmap(screen, area.width, area.height);
                let previous = SelectObject(memory, bitmap.into());
                Self {
                    memory,
                    bitmap,
                    previous,
                }
            };
            let copied = unsafe {
                BitBlt(
                    snapshot.memory,
                    0,
                    0,
                    area.width,
                    area.height,
                    Some(screen),
                    area.left,
                    area.top,
                    SRCCOPY,
                )
            };
            unsafe { ReleaseDC(None, screen) };
            copied.ok().map(|()| snapshot)
        }

        fn brightness(&self, x: i32, y: i32) -> f64 {
            let color = unsafe { GetPixel(self.memory, x, y) };
            if color.0 == CLR_INVALID {
                return UNREADABLE_BRIGHTNESS;
            }
            let [red, green, blue, _] = color.0.to_le_bytes();
            luma(red, green, blue)
        }
    }

    impl Drop for Snapshot {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.memory, self.previous);
                let _ = DeleteObject(self.bitmap.into());
                let _ = DeleteDC(self.memory);
            }
        }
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
