use crate::{
    MASCOT_SIZE,
    geometry::{Point, Size},
    perlin::Noise2D,
    random::Random,
    sensor::ScreenColor,
};

const BASE_SPEED: f64 = 45.0;
const WOBBLE_FREQUENCY: f64 = 0.5;
const WOBBLE_AMPLITUDE: f64 = 15.0;
const ARRIVE_THRESHOLD: f64 = 3.0;
const LIGHT_BIAS: f64 = 100.0;
const FLEE_DISTANCE: f64 = 200.0;

pub(crate) struct Movement {
    screen: Size,
    position: Point,
    destination: Option<Point>,
    speed_multiplier: f64,
    noise: Noise2D,
    time: f64,
}

impl Movement {
    pub(crate) fn new(screen: Size, noise_seed: u32) -> Self {
        Self {
            screen,
            position: Point::new(
                (screen.width - MASCOT_SIZE) / 2.0,
                (screen.height - MASCOT_SIZE) / 2.0,
            ),
            destination: None,
            speed_multiplier: 1.0,
            noise: Noise2D::new(noise_seed),
            time: 0.0,
        }
    }

    pub(crate) fn position(&self) -> Point {
        self.position
    }

    pub(crate) fn destination(&self) -> Option<Point> {
        self.destination
    }

    pub(crate) fn move_to(&mut self, position: Point) {
        self.position = position;
    }

    pub(crate) fn set_speed_multiplier(&mut self, multiplier: f64) {
        self.speed_multiplier = multiplier;
    }

    pub(crate) fn set_screen(&mut self, screen: Size) {
        self.screen = screen;
        self.clamp();
    }

    pub(crate) fn pick_destination(&mut self, random: &mut impl Random) {
        self.destination = Some(self.random_point(random));
    }

    pub(crate) fn pick_destination_toward_light(
        &mut self,
        color: &ScreenColor,
        random: &mut impl Random,
    ) {
        let (dx, dy) = color.brightest_direction();
        let base = self.random_point(random);
        self.destination = Some(self.clamped(base.offset(dx * LIGHT_BIAS, dy * LIGHT_BIAS)));
    }

    pub(crate) fn flee_from(&mut self, threat: Point) {
        let center = self.position.offset(MASCOT_SIZE / 2.0, MASCOT_SIZE / 2.0);
        self.head_away(threat, center);
    }

    pub(crate) fn reverse(&mut self) {
        if let Some(destination) = self.destination {
            self.head_away(destination, self.position);
        }
    }

    pub(crate) fn update(&mut self, seconds: f64) {
        let Some(destination) = self.destination else {
            return;
        };
        self.time += seconds;
        let distance = self.position.distance_to(destination);
        if distance < ARRIVE_THRESHOLD {
            return;
        }
        let step = (BASE_SPEED * self.speed_multiplier * seconds).min(distance);
        let wobble = self.noise.at(self.time * WOBBLE_FREQUENCY, 0.0) * WOBBLE_AMPLITUDE * seconds;
        let nx = (destination.x - self.position.x) / distance;
        let ny = (destination.y - self.position.y) / distance;
        let moved = self
            .position
            .offset(nx * step - ny * wobble, ny * step + nx * wobble);
        self.position = self.clamped(moved);
    }

    pub(crate) fn has_arrived(&self) -> bool {
        self.destination
            .is_none_or(|destination| self.position.distance_to(destination) < ARRIVE_THRESHOLD)
    }

    fn head_away(&mut self, from: Point, origin: Point) {
        let distance = from.distance_to(origin);
        let (dx, dy) = if distance > 0.0 {
            (
                (origin.x - from.x) / distance,
                (origin.y - from.y) / distance,
            )
        } else {
            (0.0, 0.0)
        };
        self.destination =
            Some(self.clamped(self.position.offset(dx * FLEE_DISTANCE, dy * FLEE_DISTANCE)));
    }

    fn random_point(&self, random: &mut impl Random) -> Point {
        Point::new(
            random.unit() * (self.screen.width - MASCOT_SIZE),
            random.unit() * (self.screen.height - MASCOT_SIZE),
        )
    }

    fn clamp(&mut self) {
        self.position = self.clamped(self.position);
    }

    fn clamped(&self, point: Point) -> Point {
        Point::new(
            point.x.min(self.screen.width - MASCOT_SIZE).max(0.0),
            point.y.min(self.screen.height - MASCOT_SIZE).max(0.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::testing::Fixed;

    const SCREEN: Size = Size::new(1920.0, 1080.0);

    fn movement() -> Movement {
        Movement::new(SCREEN, 1)
    }

    // 最初の位置は画面の中央である。
    #[test]
    fn starts_at_the_center_of_the_screen() {
        assert_eq!(movement().position(), Point::new(900.0, 480.0));
    }

    // 目的地は、マスコットが画面に収まる範囲から乱数で選ばれる。
    #[test]
    fn picks_a_destination_inside_the_screen() {
        let mut movement = movement();
        movement.pick_destination(&mut Fixed(0.0));
        assert_eq!(movement.destination(), Some(Point::new(0.0, 0.0)));
        movement.pick_destination(&mut Fixed(0.5));
        assert_eq!(movement.destination(), Some(Point::new(900.0, 480.0)));
        movement.pick_destination(&mut Fixed(1.0));
        assert_eq!(movement.destination(), Some(Point::new(1800.0, 960.0)));
    }

    // 更新すると、速度と経過時間の分だけ目的地に近づく。
    #[test]
    fn update_moves_toward_the_destination_by_speed_and_time() {
        let mut movement = movement();
        movement.pick_destination(&mut Fixed(0.0));
        let destination = Point::new(0.0, 0.0);
        let before = movement.position().distance_to(destination);
        for _ in 0..60 {
            movement.update(1.0 / 60.0);
        }
        let travelled = before - movement.position().distance_to(destination);
        assert!((travelled - 45.0).abs() < 1.0, "travelled {travelled}");
    }

    // 速度の倍率を上げると、その分だけ速く進む。
    #[test]
    fn speed_multiplier_scales_the_distance() {
        let mut movement = movement();
        movement.set_speed_multiplier(2.0);
        movement.pick_destination(&mut Fixed(0.0));
        let before = movement.position().distance_to(Point::new(0.0, 0.0));
        for _ in 0..60 {
            movement.update(1.0 / 60.0);
        }
        let travelled = before - movement.position().distance_to(Point::new(0.0, 0.0));
        assert!((travelled - 90.0).abs() < 1.0, "travelled {travelled}");
    }

    // 進む途中で、進行方向の横にゆらぐ。
    #[test]
    fn update_wobbles_sideways() {
        let mut movement = movement();
        movement.move_to(Point::new(900.0, 480.0));
        movement.pick_destination(&mut Fixed(0.5));
        movement.destination = Some(Point::new(1800.0, 480.0));
        let mut widest: f64 = 0.0;
        for _ in 0..600 {
            movement.update(1.0 / 60.0);
            widest = widest.max((movement.position().y - 480.0).abs());
        }
        assert!(widest > 0.5, "widest {widest}");
        assert!(widest < 40.0, "widest {widest}");
    }

    // 横のゆらぎは、歩いた時間のノイズに、振れ幅15と経過時間を掛けた大きさである。
    #[test]
    fn wobble_follows_the_noise_of_the_walking_time() {
        let mut movement = Movement::new(SCREEN, 42);
        movement.destination = Some(Point::new(1800.0, 480.0));
        movement.update(0.5);
        let noise = Noise2D::new(42).at(0.25, 0.0);
        assert!(noise.abs() > 0.1);
        assert!((movement.position().x - 922.5).abs() < 1e-9);
        assert!((movement.position().y - (480.0 + noise * 15.0 * 0.5)).abs() < 1e-9);
    }

    // 目的地を通り過ぎない。
    #[test]
    fn update_does_not_pass_the_destination() {
        let mut movement = movement();
        movement.destination = Some(Point::new(910.0, 480.0));
        movement.update(10.0);
        assert!(movement.position().x <= 910.0 + 1e-9);
        assert!(movement.position().x > 900.0);
    }

    // 目的地がなければ動かず、到着済みとして扱われる。
    #[test]
    fn without_a_destination_it_stays_and_counts_as_arrived() {
        let mut movement = movement();
        movement.update(1.0);
        assert_eq!(movement.position(), Point::new(900.0, 480.0));
        assert!(movement.has_arrived());
    }

    // 目的地から3px未満なら到着で、3px以上なら到着ではない。
    #[test]
    fn arrives_within_three_pixels_of_the_destination() {
        let mut movement = movement();
        movement.destination = Some(Point::new(902.9, 480.0));
        assert!(movement.has_arrived());
        movement.update(1.0);
        assert_eq!(movement.position(), Point::new(900.0, 480.0));
        movement.destination = Some(Point::new(903.0, 480.0));
        assert!(!movement.has_arrived());
        movement.update(0.01);
        assert!(movement.position().x > 900.0);
    }

    // 画面の大きさが変わると、位置が新しい画面の中に収められる。
    #[test]
    fn a_smaller_screen_pulls_the_position_inside() {
        let mut movement = movement();
        movement.set_screen(Size::new(800.0, 400.0));
        assert_eq!(movement.position(), Point::new(680.0, 280.0));
    }

    // 明るい方向に100px寄せた目的地が選ばれ、画面の中に収められる。
    #[test]
    fn destination_toward_light_is_biased_by_a_hundred_pixels() {
        let mut movement = movement();
        let dark = ScreenColor::uniform(10.0);
        movement.pick_destination_toward_light(
            &ScreenColor {
                right: 90.0,
                ..dark
            },
            &mut Fixed(0.5),
        );
        assert_eq!(movement.destination(), Some(Point::new(1000.0, 480.0)));
        movement.pick_destination_toward_light(&ScreenColor { top: 90.0, ..dark }, &mut Fixed(0.5));
        assert_eq!(movement.destination(), Some(Point::new(900.0, 380.0)));
        movement.pick_destination_toward_light(
            &ScreenColor {
                bottom: 90.0,
                ..dark
            },
            &mut Fixed(1.0),
        );
        assert_eq!(movement.destination(), Some(Point::new(1800.0, 960.0)));
        movement
            .pick_destination_toward_light(&ScreenColor { left: 90.0, ..dark }, &mut Fixed(0.0));
        assert_eq!(movement.destination(), Some(Point::new(0.0, 0.0)));
    }

    // 逃げる目的地は、相手と反対の方向へ200px先である。
    #[test]
    fn flees_two_hundred_pixels_away_from_the_threat() {
        let mut movement = movement();
        movement.flee_from(Point::new(860.0, 540.0));
        assert_eq!(movement.destination(), Some(Point::new(1100.0, 480.0)));
        movement.flee_from(Point::new(960.0, 640.0));
        assert_eq!(movement.destination(), Some(Point::new(900.0, 280.0)));
    }

    // 逃げる目的地は画面の中に収められる。
    #[test]
    fn flee_destination_stays_inside_the_screen() {
        let mut movement = movement();
        movement.move_to(Point::new(1750.0, 900.0));
        movement.flee_from(Point::new(1710.0, 860.0));
        assert_eq!(movement.destination(), Some(Point::new(1800.0, 960.0)));
    }

    // 相手がマスコットの中心にいるときは、その場を目的地にする。
    #[test]
    fn a_threat_at_the_center_keeps_the_mascot_in_place() {
        let mut movement = movement();
        movement.flee_from(Point::new(960.0, 540.0));
        assert_eq!(movement.destination(), Some(Point::new(900.0, 480.0)));
    }

    // 引き返すと、目的地と反対の方向へ200px先が新しい目的地になる。
    #[test]
    fn reverse_heads_two_hundred_pixels_away_from_the_destination() {
        let mut movement = movement();
        movement.destination = Some(Point::new(1500.0, 480.0));
        movement.reverse();
        assert_eq!(movement.destination(), Some(Point::new(700.0, 480.0)));
    }

    // 目的地がなければ、引き返しても目的地はできない。
    #[test]
    fn reverse_without_a_destination_does_nothing() {
        let mut movement = movement();
        movement.reverse();
        assert_eq!(movement.destination(), None);
    }
}
