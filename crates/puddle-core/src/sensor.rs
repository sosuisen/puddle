use crate::{MASCOT_SIZE, geometry::Point};

const SAMPLE_DISTANCE: f64 = 30.0;

/// The brightness of the screen on four sides of the mascot, from 0 to 255.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenColor {
    /// The brightness above the mascot.
    pub top: f64,
    /// The brightness to the right of the mascot.
    pub right: f64,
    /// The brightness below the mascot.
    pub bottom: f64,
    /// The brightness to the left of the mascot.
    pub left: f64,
}

impl ScreenColor {
    /// Creates a color that has the same brightness on all sides.
    #[must_use]
    pub const fn uniform(brightness: f64) -> Self {
        Self {
            top: brightness,
            right: brightness,
            bottom: brightness,
            left: brightness,
        }
    }

    pub(crate) fn brightness(&self) -> f64 {
        (self.top + self.right + self.bottom + self.left) / 4.0
    }

    pub(crate) fn brightest_direction(&self) -> (f64, f64) {
        let sides = [
            (self.top, (0.0, -1.0)),
            (self.right, (1.0, 0.0)),
            (self.bottom, (0.0, 1.0)),
            (self.left, (-1.0, 0.0)),
        ];
        sides
            .into_iter()
            .reduce(|best, side| if side.0 > best.0 { side } else { best })
            .map_or((0.0, 0.0), |side| side.1)
    }
}

/// Returns the brightness of a color, from 0 to 255.
#[must_use]
pub fn luma(red: u8, green: u8, blue: u8) -> f64 {
    0.299 * f64::from(red) + 0.587 * f64::from(green) + 0.114 * f64::from(blue)
}

/// Returns the physical pixels to read for a [`ScreenColor`]: top, right, bottom, left.
///
/// `position` is the top left corner of the mascot in logical pixels.
/// `scale` is the number of physical pixels per logical pixel.
#[must_use]
pub fn sample_points(position: Point, scale: f64) -> [(i32, i32); 4] {
    let center = position.offset(MASCOT_SIZE / 2.0, MASCOT_SIZE / 2.0);
    let physical = |dx: f64, dy: f64| {
        let point = center.offset(dx * SAMPLE_DISTANCE, dy * SAMPLE_DISTANCE);
        ((point.x * scale) as i32, (point.y * scale) as i32)
    };
    [
        physical(0.0, -1.0),
        physical(1.0, 0.0),
        physical(0.0, 1.0),
        physical(-1.0, 0.0),
    ]
}

/// The square of physical pixels to copy from the screen for a [`ScreenColor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleArea {
    /// The left edge of the square on the screen.
    pub left: i32,
    /// The top edge of the square on the screen.
    pub top: i32,
    /// The width of the square.
    pub width: i32,
    /// The height of the square.
    pub height: i32,
    /// The pixels to read, counted from the left top corner of the square: top, right, bottom, left.
    pub points: [(i32, i32); 4],
}

/// Returns the area of the screen that holds the four pixels to read for a [`ScreenColor`].
///
/// `position` is the top left corner of the mascot in logical pixels.
/// `scale` is the number of physical pixels per logical pixel.
#[must_use]
pub fn sample_area(position: Point, scale: f64) -> SampleArea {
    let [top, right, bottom, left] = sample_points(position, scale);
    SampleArea {
        left: left.0,
        top: top.1,
        width: right.0 - left.0 + 1,
        height: bottom.1 - top.1 + 1,
        points: [top, right, bottom, left].map(|(x, y)| (x - left.0, y - top.1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 明るさは4方向の平均である。
    #[test]
    fn brightness_is_the_mean_of_the_four_sides() {
        let color = ScreenColor {
            top: 0.0,
            right: 100.0,
            bottom: 200.0,
            left: 20.0,
        };
        assert_eq!(color.brightness(), 80.0);
    }

    // 最も明るい方向が選ばれる。同じ明るさなら、上、右、下、左の順で先のものが選ばれる。
    #[test]
    fn brightest_direction_points_to_the_brightest_side() {
        let dark = ScreenColor::uniform(10.0);
        assert_eq!(dark.brightest_direction(), (0.0, -1.0));
        assert_eq!(
            ScreenColor { top: 50.0, ..dark }.brightest_direction(),
            (0.0, -1.0)
        );
        assert_eq!(
            ScreenColor {
                right: 50.0,
                ..dark
            }
            .brightest_direction(),
            (1.0, 0.0)
        );
        assert_eq!(
            ScreenColor {
                bottom: 50.0,
                ..dark
            }
            .brightest_direction(),
            (0.0, 1.0)
        );
        assert_eq!(
            ScreenColor { left: 50.0, ..dark }.brightest_direction(),
            (-1.0, 0.0)
        );
    }

    // 白の明るさは255、黒は0、緑は赤や青より明るい。
    #[test]
    fn luma_weighs_green_most() {
        assert!((luma(255, 255, 255) - 255.0).abs() < 1e-9);
        assert_eq!(luma(0, 0, 0), 0.0);
        assert!((luma(255, 0, 0) - 76.245).abs() < 1e-9);
        assert!((luma(0, 255, 0) - 149.685).abs() < 1e-9);
        assert!((luma(0, 0, 255) - 29.07).abs() < 1e-9);
    }

    // 色を読む4点は、マスコットの中心から上下左右に30px離れ、表示倍率で物理ピクセルに直される。
    #[test]
    fn sample_points_are_thirty_pixels_from_the_center_in_physical_pixels() {
        assert_eq!(
            sample_points(Point::new(100.0, 200.0), 1.5),
            [(240, 345), (285, 390), (240, 435), (195, 390)]
        );
    }

    // 色を読む範囲は、4点を囲む矩形で、4点の位置はその矩形の中の位置で返される。
    #[test]
    fn sample_area_is_the_rectangle_around_the_four_points() {
        assert_eq!(
            sample_area(Point::new(100.0, 200.0), 1.5),
            SampleArea {
                left: 195,
                top: 345,
                width: 91,
                height: 91,
                points: [(45, 0), (90, 45), (45, 90), (0, 45)],
            }
        );
    }

    // 表示倍率が1のとき、色を読む範囲は61pxの正方形である。
    #[test]
    fn sample_area_is_sixty_one_pixels_wide_at_scale_one() {
        assert_eq!(
            sample_area(Point::new(0.0, 0.0), 1.0),
            SampleArea {
                left: 30,
                top: 30,
                width: 61,
                height: 61,
                points: [(30, 0), (60, 30), (30, 60), (0, 30)],
            }
        );
    }
}
