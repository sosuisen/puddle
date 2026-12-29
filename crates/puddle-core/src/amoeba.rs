use std::f64::consts::TAU;

use crate::{MASCOT_SIZE, geometry::Point, perlin::Noise2D, state::State};

const POINT_COUNT: usize = 10;
const BASE_RADIUS: f64 = 40.0;
const EYE_OFFSET_X: f64 = 10.0;
const EYE_OFFSET_Y: f64 = -5.0;
const EYE_HEIGHT: f64 = 6.0;
const EYE_HALF_WIDTH: f64 = 4.0;
const GAZE_SHIFT: f64 = 7.0;
const MOUTH_OFFSET_Y: f64 = 12.0;
const MOUTH_SHOWS_AT: f64 = 0.63;

/// The shapes to draw for one frame, in a square of [`MASCOT_SIZE`] logical pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Figure {
    /// The outline of the body.
    pub body: Outline,
    /// The left and right eyes. `None` while the mascot shows no eyes.
    pub eyes: Option<[Stroke; 2]>,
    /// The open mouth. `None` while the mouth is closed.
    pub mouth: Option<Ellipse>,
    /// The letters of the snore. `None` while the mascot is awake.
    pub snore: Option<[Letter; 3]>,
}

/// A closed curve.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    /// The point where the curve starts and ends.
    pub start: Point,
    /// The cubic Bézier segments, in order.
    pub curves: Vec<Curve>,
}

/// A cubic Bézier segment that starts where the one before it ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curve {
    /// The first control point.
    pub control1: Point,
    /// The second control point.
    pub control2: Point,
    /// The end point.
    pub end: Point,
}

/// An open line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stroke {
    /// A straight line.
    Line {
        /// The start point.
        from: Point,
        /// The end point.
        to: Point,
    },
    /// A quadratic Bézier curve.
    Arc {
        /// The start point.
        from: Point,
        /// The control point.
        control: Point,
        /// The end point.
        to: Point,
    },
}

/// An ellipse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipse {
    /// The center.
    pub center: Point,
    /// The horizontal radius.
    pub radius_x: f64,
    /// The vertical radius.
    pub radius_y: f64,
}

/// One letter "z" of the snore.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Letter {
    /// The left end of the baseline.
    pub origin: Point,
    /// The font size.
    pub size: f64,
}

pub(crate) struct Pose {
    pub(crate) state: State,
    pub(crate) scale_x: f64,
    pub(crate) scale_y: f64,
    pub(crate) gaze: (f64, f64),
    pub(crate) waking_progress: f64,
}

pub(crate) struct Amoeba {
    noise: Noise2D,
    time: f64,
    noise_amplitude: f64,
    noise_speed: f64,
}

impl Amoeba {
    pub(crate) fn new(noise_seed: u32) -> Self {
        Self {
            noise: Noise2D::new(noise_seed),
            time: 0.0,
            noise_amplitude: 8.0,
            noise_speed: 1.0,
        }
    }

    pub(crate) fn set_noise(&mut self, amplitude: f64, speed: f64) {
        self.noise_amplitude = amplitude;
        self.noise_speed = speed;
    }

    pub(crate) fn advance(&mut self, ticks: f64) {
        self.time += ticks;
    }

    pub(crate) fn breath(&self) -> f64 {
        (self.time * 0.04).sin() * 0.5 + 0.5
    }

    pub(crate) fn figure(&self, pose: &Pose) -> Figure {
        let center = Point::new(MASCOT_SIZE / 2.0, MASCOT_SIZE / 2.0);
        let eye_y = center.y + EYE_OFFSET_Y + pose.gaze.1 * GAZE_SHIFT;
        let eye_xs = [-EYE_OFFSET_X, EYE_OFFSET_X]
            .map(|offset| center.x + offset + pose.gaze.0 * GAZE_SHIFT);
        Figure {
            body: self.body(
                center,
                BASE_RADIUS * pose.scale_x,
                BASE_RADIUS * pose.scale_y,
            ),
            eyes: self.eyes(pose.state, eye_xs, eye_y),
            mouth: self.mouth(pose, Point::new(center.x, eye_y + MOUTH_OFFSET_Y)),
            snore: (pose.state == State::Sleeping).then(|| self.snore(center)),
        }
    }

    fn body(&self, center: Point, radius_x: f64, radius_y: f64) -> Outline {
        let drift = self.time * 0.01 * self.noise_speed;
        let points: Vec<Point> = (0..POINT_COUNT)
            .map(|index| {
                let angle = index as f64 / POINT_COUNT as f64 * TAU;
                let bump =
                    self.noise.at(angle.cos() + drift, angle.sin() + drift) * self.noise_amplitude;
                center.offset(
                    angle.cos() * (radius_x + bump),
                    angle.sin() * (radius_y + bump),
                )
            })
            .collect();
        let at = |index: usize| points[index % POINT_COUNT];
        let curves = (0..POINT_COUNT)
            .map(|index| {
                let (before, from, to, after) = (
                    at(index + POINT_COUNT - 1),
                    at(index),
                    at(index + 1),
                    at(index + 2),
                );
                Curve {
                    control1: from.offset((to.x - before.x) / 6.0, (to.y - before.y) / 6.0),
                    control2: to.offset(-(after.x - from.x) / 6.0, -(after.y - from.y) / 6.0),
                    end: to,
                }
            })
            .collect();
        Outline {
            start: points[0],
            curves,
        }
    }

    fn eyes(&self, state: State, xs: [f64; 2], y: f64) -> Option<[Stroke; 2]> {
        let arc = |x: f64, y: f64, depth: f64| Stroke::Arc {
            from: Point::new(x - EYE_HALF_WIDTH, y),
            control: Point::new(x, y + depth),
            to: Point::new(x + EYE_HALF_WIDTH, y),
        };
        match state {
            State::Idle | State::Walking | State::Dropped => Some(xs.map(|x| Stroke::Line {
                from: Point::new(x, y - EYE_HEIGHT / 2.0),
                to: Point::new(x, y + EYE_HEIGHT / 2.0),
            })),
            State::Sleeping => {
                let breath = self.breath();
                Some(xs.map(|x| arc(x, y + (1.0 - breath) * 1.5, 3.0 + breath * 3.0)))
            }
            State::Waking => Some(xs.map(|x| Stroke::Line {
                from: Point::new(x - EYE_HALF_WIDTH, y),
                to: Point::new(x + EYE_HALF_WIDTH, y),
            })),
            State::Happy => Some(xs.map(|x| arc(x, y, -5.0))),
            State::Surprised | State::Dragged => None,
        }
    }

    fn mouth(&self, pose: &Pose, center: Point) -> Option<Ellipse> {
        match pose.state {
            State::Sleeping => {
                let breath = self.breath();
                Some(Ellipse {
                    center,
                    radius_x: 1.5 + breath,
                    radius_y: 1.5 + breath * 2.0,
                })
            }
            State::Waking if pose.waking_progress >= MOUTH_SHOWS_AT => Some(Ellipse {
                center,
                radius_x: 3.0,
                radius_y: 4.0,
            }),
            _ => None,
        }
    }

    fn snore(&self, center: Point) -> [Letter; 3] {
        let base = center.offset(18.0, -20.0);
        let bob = |phase: f64| (self.time * 0.05 + phase).sin() * 2.0;
        [
            Letter {
                origin: base.offset(0.0, bob(0.0)),
                size: 10.0,
            },
            Letter {
                origin: base.offset(8.0, -8.0 + bob(1.0)),
                size: 13.0,
            },
            Letter {
                origin: base.offset(17.0, -18.0 + bob(2.0)),
                size: 16.0,
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(state: State) -> Pose {
        Pose {
            state,
            scale_x: 1.0,
            scale_y: 1.0,
            gaze: (0.0, 0.0),
            waking_progress: 0.0,
        }
    }

    fn still() -> Amoeba {
        let mut amoeba = Amoeba::new(7);
        amoeba.set_noise(0.0, 1.0);
        amoeba
    }

    fn close(a: Point, b: Point) -> bool {
        a.distance_to(b) < 1e-9
    }

    // ゆらぎがなければ、体は中心(60, 60)、半径40の円に乗る10個の点を通る閉じた曲線である。
    #[test]
    fn body_without_noise_passes_ten_points_on_a_circle() {
        let figure = still().figure(&pose(State::Idle));
        assert!(close(figure.body.start, Point::new(100.0, 60.0)));
        assert_eq!(figure.body.curves.len(), 10);
        for curve in &figure.body.curves {
            assert!((curve.end.distance_to(Point::new(60.0, 60.0)) - 40.0).abs() < 1e-9);
        }
        assert!(close(figure.body.curves[9].end, figure.body.start));
        assert!(close(figure.body.curves[4].end, Point::new(20.0, 60.0)));
    }

    // 体の曲線は、点をなめらかにつなぐ（制御点が前後の点の差の6分の1だけ離れる）。
    #[test]
    fn body_curves_join_the_points_smoothly() {
        let mut amoeba = Amoeba::new(7);
        amoeba.advance(30.0);
        let body = amoeba.figure(&pose(State::Idle)).body;
        let point = |index: usize| body.curves[(index + 9) % 10].end;
        for (index, curve) in body.curves.iter().enumerate() {
            let (before, from, to, after) = (
                point(index + 9),
                point(index),
                point(index + 1),
                point(index + 2),
            );
            assert!((curve.control1.x - (from.x + (to.x - before.x) / 6.0)).abs() < 1e-9);
            assert!((curve.control1.y - (from.y + (to.y - before.y) / 6.0)).abs() < 1e-9);
            assert!((curve.control2.x - (to.x - (after.x - from.x) / 6.0)).abs() < 1e-9);
            assert!((curve.control2.y - (to.y - (after.y - from.y) / 6.0)).abs() < 1e-9);
        }
    }

    // 輪郭の点は、時間とともに流れるノイズの分だけ、半径の方向にずれる。
    #[test]
    fn body_points_are_pushed_along_the_radius_by_the_drifting_noise() {
        let mut amoeba = Amoeba::new(7);
        amoeba.set_noise(8.0, 1.5);
        amoeba.advance(30.0);
        let body = amoeba
            .figure(&Pose {
                scale_x: 1.2,
                scale_y: 0.8,
                ..pose(State::Idle)
            })
            .body;
        let noise = Noise2D::new(7);
        let mut bumps = Vec::new();
        for index in 0..10 {
            let angle = f64::from(index) / 10.0 * TAU;
            let bump = noise.at(angle.cos() + 0.45, angle.sin() + 0.45) * 8.0;
            let expected = Point::new(
                60.0 + angle.cos() * (48.0 + bump),
                60.0 + angle.sin() * (32.0 + bump),
            );
            let actual = body.curves[(index as usize + 9) % 10].end;
            assert!(close(actual, expected), "point {index}");
            bumps.push(bump);
        }
        assert!(bumps.iter().any(|bump| bump.abs() > 1.0));
    }

    // 体の横と縦の倍率が、輪郭の半径に反映される。
    #[test]
    fn scale_stretches_the_body() {
        let figure = still().figure(&Pose {
            scale_x: 1.5,
            scale_y: 0.5,
            ..pose(State::Idle)
        });
        assert!(close(figure.body.start, Point::new(120.0, 60.0)));
        let bottom = figure
            .body
            .curves
            .iter()
            .map(|curve| curve.end.y)
            .fold(f64::MIN, f64::max);
        assert!(bottom < 60.0 + 20.0 + 1e-9);
        assert!(bottom > 60.0 + 18.0);
    }

    // ゆらぎがあると輪郭が円からずれ、時間とともに形が変わる。
    #[test]
    fn noise_deforms_the_body_over_time() {
        let mut amoeba = Amoeba::new(7);
        let before = amoeba.figure(&pose(State::Idle));
        let off_circle = before
            .body
            .curves
            .iter()
            .any(|curve| (curve.end.distance_to(Point::new(60.0, 60.0)) - 40.0).abs() > 0.5);
        assert!(off_circle);
        for curve in &before.body.curves {
            assert!((curve.end.distance_to(Point::new(60.0, 60.0)) - 40.0).abs() <= 8.0);
        }
        amoeba.advance(30.0);
        assert_ne!(amoeba.figure(&pose(State::Idle)).body, before.body);
    }

    // ゆらぎの速さを上げると、同じ時間でも形が違う。
    #[test]
    fn noise_speed_changes_the_shape_at_the_same_time() {
        let mut amoeba = Amoeba::new(7);
        amoeba.advance(30.0);
        let slow = amoeba.figure(&pose(State::Idle));
        amoeba.set_noise(8.0, 3.0);
        assert_ne!(amoeba.figure(&pose(State::Idle)).body, slow.body);
    }

    // 待機、歩行、着地のときの目は、縦の短い線である。
    #[test]
    fn eyes_are_vertical_lines_when_idle_walking_or_dropped() {
        for state in [State::Idle, State::Walking, State::Dropped] {
            let figure = still().figure(&pose(state));
            assert_eq!(
                figure.eyes,
                Some([
                    Stroke::Line {
                        from: Point::new(50.0, 52.0),
                        to: Point::new(50.0, 58.0)
                    },
                    Stroke::Line {
                        from: Point::new(70.0, 52.0),
                        to: Point::new(70.0, 58.0)
                    },
                ])
            );
            assert_eq!(figure.mouth, None);
            assert_eq!(figure.snore, None);
        }
    }

    // 進む方向へ、目が7pxずれる。
    #[test]
    fn eyes_shift_toward_the_gaze() {
        let figure = still().figure(&Pose {
            gaze: (1.0, -1.0),
            ..pose(State::Walking)
        });
        assert_eq!(
            figure.eyes.map(|eyes| eyes[0]),
            Some(Stroke::Line {
                from: Point::new(57.0, 45.0),
                to: Point::new(57.0, 51.0)
            })
        );
    }

    // 驚いたときと、つかまれているときは、目を描かない。
    #[test]
    fn no_eyes_when_surprised_or_dragged() {
        assert_eq!(still().figure(&pose(State::Surprised)).eyes, None);
        assert_eq!(still().figure(&pose(State::Dragged)).eyes, None);
    }

    // 喜んでいるときの目は、上に反った弧である。
    #[test]
    fn eyes_are_upward_arcs_when_happy() {
        assert_eq!(
            still().figure(&pose(State::Happy)).eyes.map(|eyes| eyes[1]),
            Some(Stroke::Arc {
                from: Point::new(66.0, 55.0),
                control: Point::new(70.0, 50.0),
                to: Point::new(74.0, 55.0)
            })
        );
    }

    // 起きる途中の目は横線で、進み具合が0.63以上になると口が開く。
    #[test]
    fn waking_shows_dash_eyes_and_opens_the_mouth_late() {
        let early = still().figure(&Pose {
            waking_progress: 0.62,
            ..pose(State::Waking)
        });
        assert_eq!(
            early.eyes.map(|eyes| eyes[0]),
            Some(Stroke::Line {
                from: Point::new(46.0, 55.0),
                to: Point::new(54.0, 55.0)
            })
        );
        assert_eq!(early.mouth, None);
        let late = still().figure(&Pose {
            waking_progress: 0.63,
            ..pose(State::Waking)
        });
        assert_eq!(
            late.mouth,
            Some(Ellipse {
                center: Point::new(60.0, 67.0),
                radius_x: 3.0,
                radius_y: 4.0
            })
        );
    }

    // 寝ているときは、目が下に反った弧になり、口が開き、zが3つ出る。
    #[test]
    fn sleeping_shows_closed_eyes_a_mouth_and_three_letters() {
        let figure = still().figure(&pose(State::Sleeping));
        assert_eq!(
            figure.eyes.map(|eyes| eyes[0]),
            Some(Stroke::Arc {
                from: Point::new(46.0, 55.75),
                control: Point::new(50.0, 60.25),
                to: Point::new(54.0, 55.75)
            })
        );
        assert_eq!(
            figure.mouth,
            Some(Ellipse {
                center: Point::new(60.0, 67.0),
                radius_x: 2.0,
                radius_y: 2.5
            })
        );
        let snore = figure.snore.expect("a sleeping mascot snores");
        assert_eq!(snore.map(|letter| letter.size), [10.0, 13.0, 16.0]);
        assert!(close(snore[0].origin, Point::new(78.0, 40.0)));
        assert!(close(
            snore[1].origin,
            Point::new(86.0, 32.0 + 1.0_f64.sin() * 2.0)
        ));
        assert!(close(
            snore[2].origin,
            Point::new(95.0, 22.0 + 2.0_f64.sin() * 2.0)
        ));
    }

    // 寝息に合わせて、口が大きくなり、目が下がって深く反る。
    #[test]
    fn breathing_moves_the_mouth_and_the_eyes() {
        let mut amoeba = still();
        amoeba.advance(std::f64::consts::FRAC_PI_2 / 0.04);
        assert!((amoeba.breath() - 1.0).abs() < 1e-9);
        let figure = amoeba.figure(&pose(State::Sleeping));
        let mouth = figure.mouth.expect("a sleeping mascot opens the mouth");
        assert!((mouth.radius_x - 2.5).abs() < 1e-9);
        assert!((mouth.radius_y - 3.5).abs() < 1e-9);
        let Some([Stroke::Arc { from, control, .. }, _]) = figure.eyes else {
            panic!("a sleeping mascot has arc eyes");
        };
        assert!(close(from, Point::new(46.0, 55.0)));
        assert!(close(control, Point::new(50.0, 61.0)));
    }
}
