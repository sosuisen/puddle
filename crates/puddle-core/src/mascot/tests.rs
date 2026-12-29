use super::*;
use crate::{
    amoeba::Stroke,
    random::testing::{Fixed, Script},
};

const BRIGHT: ScreenColor = ScreenColor::uniform(200.0);
const DARK: ScreenColor = ScreenColor::uniform(0.0);
const STEP: usize = 20;
const POLL: u64 = 500;

const fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn mascot(unit: f64) -> Mascot<Fixed> {
    Mascot::new(Size::new(1920.0, 1080.0), Fixed(unit))
}

fn run(mascot: &mut Mascot<Fixed>, from: u64, to: u64) -> Figure {
    live(mascot, from, to, None)
}

fn live(mascot: &mut Mascot<Fixed>, from: u64, to: u64, color: Option<ScreenColor>) -> Figure {
    let mut figure = mascot.frame(ms(from));
    for time in (from..=to).step_by(STEP) {
        if let Some(color) = color
            && time % POLL == 0
        {
            mascot.sense(ms(time), color);
        }
        figure = mascot.frame(ms(time));
    }
    figure
}

fn click(mascot: &mut Mascot<Fixed>, time: u64, at: Point) {
    mascot.pointer_pressed(at);
    mascot.pointer_released(ms(time));
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

// 最初は、休憩モードの待機で、画面の中央にいる。
#[test]
fn starts_idle_in_rest_mode_at_the_center() {
    let mascot = mascot(0.4);
    assert_eq!(mascot.state(), State::Idle);
    assert_eq!(mascot.mode(), Mode::Rest);
    assert_eq!(mascot.position(), Point::new(900.0, 480.0));
}

// 休憩モードでは、3秒から15秒の待機のあとに歩き始める。
#[test]
fn starts_walking_after_three_to_fifteen_seconds_in_rest_mode() {
    let mut soonest = mascot(0.0);
    run(&mut soonest, 0, 2980);
    assert_eq!(soonest.state(), State::Idle);
    soonest.frame(ms(3000));
    assert_eq!(soonest.state(), State::Walking);

    let mut latest = mascot(0.99);
    run(&mut latest, 0, 14860);
    assert_eq!(latest.state(), State::Idle);
    latest.frame(ms(14880));
    assert_eq!(latest.state(), State::Walking);
}

// 歩いて目的地に着くと、待機に戻る。
#[test]
fn returns_to_idle_on_arrival() {
    let mut mascot = mascot(0.4);
    run(&mut mascot, 0, 7800);
    assert_eq!(mascot.state(), State::Walking);
    run(&mut mascot, 7800, 13000);
    assert_eq!(mascot.state(), State::Idle);
    assert!(mascot.position().distance_to(Point::new(720.0, 384.0)) < 3.0);
}

// 歩いている間は進む方向を見て、待機中は正面を見る。
#[test]
fn looks_where_it_walks() {
    let mut mascot = mascot(0.4);
    assert_eq!(mascot.pose(ms(0)).gaze, (0.0, 0.0));
    run(&mut mascot, 0, 7800);
    let (x, y) = mascot.pose(ms(7800)).gaze;
    assert!((x + 180.0 / 204.0).abs() < 0.01, "x {x}");
    assert!((y + 96.0 / 204.0).abs() < 0.01, "y {y}");
    let figure = mascot.frame(ms(7820));
    let Some([Stroke::Line { from, .. }, _]) = figure.eyes else {
        panic!("a walking mascot has line eyes");
    };
    assert!(from.x < 45.0);
    run(&mut mascot, 7820, 13_000);
    assert_eq!(mascot.state(), State::Idle);
    assert_eq!(mascot.pose(ms(13_000)).gaze, (0.0, 0.0));
}

// 乱数が違えば、体のゆらぎ方が違う。
#[test]
fn different_random_numbers_give_different_shapes() {
    assert_ne!(mascot(0.4).frame(ms(0)).body, mascot(0.6).frame(ms(0)).body);
}

// 休憩モードで30秒たつと寝る。
#[test]
fn falls_asleep_after_thirty_seconds_in_rest_mode() {
    let mut mascot = mascot(0.4);
    live(&mut mascot, 0, 29980, Some(BRIGHT));
    assert_ne!(mascot.state(), State::Sleeping);
    live(&mut mascot, 30000, 30000, Some(BRIGHT));
    assert_eq!(mascot.state(), State::Sleeping);
}

// 休憩モードで寝ると、3分後にひとりでに起き、1.9秒かけて待機に戻る。
#[test]
fn wakes_by_itself_three_minutes_after_falling_asleep_in_rest_mode() {
    let mut mascot = mascot(0.4);
    live(&mut mascot, 0, 209_980, Some(BRIGHT));
    assert_eq!(mascot.state(), State::Sleeping);
    live(&mut mascot, 210_000, 211_880, Some(BRIGHT));
    assert_eq!(mascot.state(), State::Waking);
    mascot.frame(ms(211_900));
    assert_eq!(mascot.state(), State::Idle);
}

// 起きたあとは、眠気を0から数え直す。
#[test]
fn sleepiness_starts_over_after_waking() {
    let mut mascot = mascot(0.4);
    live(&mut mascot, 0, 239_980, Some(BRIGHT));
    assert_ne!(mascot.state(), State::Sleeping);
    live(&mut mascot, 240_000, 240_000, Some(BRIGHT));
    assert_eq!(mascot.state(), State::Sleeping);
}

// 寝ているところをクリックすると起きる。
#[test]
fn a_click_wakes_a_sleeping_mascot() {
    let mut mascot = mascot(0.4);
    mascot.force_sleep(ms(100));
    assert_eq!(mascot.state(), State::Sleeping);
    click(&mut mascot, 500, Point::new(960.0, 540.0));
    assert_eq!(mascot.state(), State::Waking);
    run(&mut mascot, 500, 2380);
    assert_eq!(mascot.state(), State::Waking);
    mascot.frame(ms(2400));
    assert_eq!(mascot.state(), State::Idle);
}

// 起きる途中は、平たい体が後半で元に戻り、終わりぎわに口が開く。
#[test]
fn waking_restores_the_body_and_opens_the_mouth_at_the_end() {
    let mut mascot = mascot(0.4);
    mascot.force_sleep(ms(0));
    click(&mut mascot, 1000, Point::new(960.0, 540.0));
    let scale = |mascot: &Mascot<Fixed>, time| {
        let pose = mascot.pose(ms(time));
        (pose.scale_x, pose.scale_y)
    };
    assert_eq!(scale(&mascot, 1000), (1.3, 0.5));
    assert_eq!(scale(&mascot, 1600), (1.3, 0.5));
    let (x, y) = scale(&mascot, 1900);
    assert!(close(x, 1.15) && close(y, 0.75));
    let (x, y) = scale(&mascot, 2200);
    assert!(close(x, 1.0) && close(y, 1.0));
    assert!(close(mascot.pose(ms(1950)).waking_progress, 0.5));
    assert_eq!(mascot.frame(ms(2180)).mouth, None);
    assert!(mascot.frame(ms(2200)).mouth.is_some());
}

// 寝ている間は、寝息に合わせて体が伸び縮みし、動きが3分の1の速さになる。
#[test]
fn sleeping_breathes_at_a_third_of_the_speed() {
    let mut mascot = mascot(0.4);
    run(&mut mascot, 0, 1000);
    mascot.force_sleep(ms(1000));
    let figure = run(&mut mascot, 1000, 4000);
    let letters = figure.snore.expect("a sleeping mascot snores");
    assert!((letters[0].origin.y - (40.0 + 6.0_f64.sin() * 2.0)).abs() < 1e-6);
    let breath = 4.8_f64.sin() * 0.5 + 0.5;
    let pose = mascot.pose(ms(4000));
    assert!((pose.scale_x - (1.4 - breath * 0.2)).abs() < 1e-6);
    assert!((pose.scale_y - (0.4 + breath * 0.25)).abs() < 1e-6);
}

// 待機中にクリックすると驚き、0.75秒後にマウスと反対の方向へ逃げる。
#[test]
fn a_click_surprises_and_then_the_mascot_flees_from_the_pointer() {
    let mut mascot = mascot(0.4);
    mascot.pointer_entered(ms(900), Point::new(930.0, 540.0));
    click(&mut mascot, 1000, Point::new(930.0, 540.0));
    assert_eq!(mascot.state(), State::Surprised);
    assert_eq!(mascot.frame(ms(1000)).eyes, None);
    run(&mut mascot, 1000, 1740);
    assert_eq!(mascot.state(), State::Surprised);
    mascot.frame(ms(1750));
    assert_eq!(mascot.state(), State::Walking);
    run(&mut mascot, 1750, 2750);
    assert!((mascot.position().x - 945.0).abs() < 2.0);
    assert!((mascot.position().y - 480.0).abs() < 5.0);
}

// 驚いたあとは、最後にマウスが動いた位置から逃げる。
#[test]
fn flees_from_where_the_pointer_last_moved() {
    let mut mascot = mascot(0.4);
    mascot.pointer_entered(ms(900), Point::new(930.0, 540.0));
    mascot.pointer_moved(ms(950), Point::new(960.0, 510.0));
    click(&mut mascot, 1000, Point::new(960.0, 510.0));
    run(&mut mascot, 1000, 2750);
    assert!((mascot.position().x - 900.0).abs() < 5.0);
    assert!((mascot.position().y - 525.0).abs() < 2.0);
}

// マウスを乗せて1秒たってから動かすと喜び、マウスが離れて2秒たつと待機に戻る。
#[test]
fn hovering_for_a_second_pets_the_mascot_until_two_seconds_after_leaving() {
    let mut mascot = mascot(0.4);
    mascot.pointer_entered(ms(1000), Point::new(950.0, 530.0));
    mascot.pointer_moved(ms(1980), Point::new(951.0, 530.0));
    assert_eq!(mascot.state(), State::Idle);
    mascot.pointer_moved(ms(2000), Point::new(952.0, 530.0));
    assert_eq!(mascot.state(), State::Happy);
    assert!(matches!(
        mascot.frame(ms(2000)).eyes,
        Some([Stroke::Arc { .. }, Stroke::Arc { .. }])
    ));
    mascot.pointer_left(ms(3000));
    run(&mut mascot, 3000, 4980);
    assert_eq!(mascot.state(), State::Happy);
    mascot.frame(ms(5000));
    assert_eq!(mascot.state(), State::Idle);
}

// 喜んでいる間にマウスがもう一度離れても、最初に離れてから2秒で待機に戻る。
#[test]
fn a_second_leave_does_not_delay_the_end_of_petting() {
    let mut mascot = mascot(0.4);
    mascot.pointer_entered(ms(1000), Point::new(950.0, 530.0));
    mascot.pointer_moved(ms(2000), Point::new(951.0, 530.0));
    mascot.pointer_left(ms(3000));
    mascot.pointer_entered(ms(3500), Point::new(950.0, 530.0));
    mascot.pointer_left(ms(4000));
    run(&mut mascot, 4000, 5000);
    assert_eq!(mascot.state(), State::Idle);
}

// 喜んでいないときにマウスが離れても、あとで喜んだ状態は終わらない。
#[test]
fn leaving_while_not_happy_does_not_end_a_later_petting() {
    let mut mascot = mascot(0.99);
    mascot.pointer_entered(ms(0), Point::new(950.0, 530.0));
    mascot.pointer_left(ms(100));
    mascot.pointer_entered(ms(200), Point::new(950.0, 530.0));
    mascot.pointer_moved(ms(1200), Point::new(951.0, 530.0));
    assert_eq!(mascot.state(), State::Happy);
    run(&mut mascot, 1200, 10_000);
    assert_eq!(mascot.state(), State::Happy);
}

// マウスを速く動かすと、なでた時間が数え直しになり、喜ばない。
#[test]
fn a_fast_pointer_does_not_pet() {
    let mut mascot = mascot(0.4);
    mascot.pointer_entered(ms(1000), Point::new(900.0, 530.0));
    mascot.pointer_moved(ms(1100), Point::new(950.0, 530.0));
    mascot.pointer_moved(ms(2100), Point::new(951.0, 530.0));
    mascot.pointer_moved(ms(3200), Point::new(952.0, 530.0));
    assert_eq!(mascot.state(), State::Idle);
}

// 秒速500px未満の動きは、なでた時間を数え直さない。
#[test]
fn a_pointer_slower_than_five_hundred_pixels_a_second_still_pets() {
    let mut mascot = mascot(0.4);
    mascot.pointer_entered(ms(1000), Point::new(900.0, 530.0));
    mascot.pointer_moved(ms(1100), Point::new(949.0, 530.0));
    mascot.pointer_moved(ms(2000), Point::new(950.0, 530.0));
    assert_eq!(mascot.state(), State::Happy);
}

// 押したまま5pxより大きく動かすと、つかまれてマウスについて行き、離すと着地して0.4秒後に待機に戻る。
#[test]
fn dragging_carries_the_mascot_and_dropping_returns_to_idle() {
    let mut mascot = mascot(0.4);
    mascot.pointer_pressed(Point::new(950.0, 530.0));
    mascot.pointer_dragged(ms(1000), Point::new(953.0, 534.0));
    assert_eq!(mascot.state(), State::Idle);
    assert_eq!(mascot.position(), Point::new(900.0, 480.0));
    mascot.pointer_dragged(ms(1020), Point::new(954.0, 534.0));
    assert_eq!(mascot.state(), State::Dragged);
    assert_eq!(mascot.position(), Point::new(894.0, 474.0));
    let pose = mascot.pose(ms(1020));
    assert_eq!((pose.scale_x, pose.scale_y), (0.6, 0.8));
    assert_eq!(mascot.frame(ms(1020)).eyes, None);
    mascot.pointer_dragged(ms(1040), Point::new(300.0, 200.0));
    assert_eq!(mascot.position(), Point::new(240.0, 140.0));

    mascot.pointer_released(ms(2000));
    assert_eq!(mascot.state(), State::Dropped);
    let pose = mascot.pose(ms(2000));
    assert!(close(pose.scale_x, 1.3) && close(pose.scale_y, 0.6));
    let pose = mascot.pose(ms(2200));
    assert!(close(pose.scale_x, 1.15) && close(pose.scale_y, 0.8));
    run(&mut mascot, 2000, 2380);
    assert_eq!(mascot.state(), State::Dropped);
    mascot.frame(ms(2400));
    assert_eq!(mascot.state(), State::Idle);
    mascot.pointer_dragged(ms(2500), Point::new(900.0, 900.0));
    assert_eq!(mascot.position(), Point::new(240.0, 140.0));
}

// 押さずにボタンを離しても、何も起きない。
#[test]
fn a_release_without_a_press_does_nothing() {
    let mut mascot = mascot(0.4);
    mascot.pointer_released(ms(1000));
    assert_eq!(mascot.state(), State::Idle);
    mascot.pointer_dragged(ms(1100), Point::new(0.0, 0.0));
    assert_eq!(mascot.position(), Point::new(900.0, 480.0));
}

// ドラッグを終えたあとの次のボタンの離しは、クリックにならない。
#[test]
fn a_drag_does_not_leave_a_click_behind() {
    let mut mascot = mascot(0.4);
    mascot.pointer_pressed(Point::new(950.0, 530.0));
    mascot.pointer_dragged(ms(1000), Point::new(990.0, 530.0));
    mascot.pointer_released(ms(1100));
    mascot.pointer_released(ms(1200));
    assert_eq!(mascot.state(), State::Dropped);
}

// 寝ているマスコットは、つかんで運んでも起きない。
#[test]
fn a_sleeping_mascot_stays_asleep_while_carried() {
    let mut mascot = mascot(0.4);
    mascot.force_sleep(ms(0));
    mascot.pointer_pressed(Point::new(950.0, 530.0));
    mascot.pointer_dragged(ms(1000), Point::new(500.0, 500.0));
    mascot.pointer_released(ms(1100));
    assert_eq!(mascot.state(), State::Sleeping);
    assert_eq!(mascot.position(), Point::new(440.0, 440.0));
}

// 押すと、なでた時間が数え直しになる。
#[test]
fn a_press_starts_the_hover_time_over() {
    let mut mascot = mascot(0.99);
    mascot.pointer_entered(ms(0), Point::new(950.0, 530.0));
    mascot.pointer_pressed(Point::new(950.0, 530.0));
    mascot.pointer_moved(ms(1500), Point::new(951.0, 530.0));
    assert_eq!(mascot.state(), State::Idle);
}

// ドラッグ中にマウスが入り直しても、なで始めたとは扱わない。
#[test]
fn entering_during_a_drag_does_not_start_petting() {
    let mut mascot = mascot(0.99);
    mascot.pointer_pressed(Point::new(950.0, 530.0));
    mascot.pointer_dragged(ms(100), Point::new(990.0, 530.0));
    mascot.pointer_entered(ms(200), Point::new(990.0, 530.0));
    mascot.pointer_released(ms(300));
    run(&mut mascot, 300, 700);
    mascot.pointer_moved(ms(1500), Point::new(991.0, 530.0));
    assert_eq!(mascot.state(), State::Idle);
}

// マウスが乗っている間は眠気がたまらず、離れてから30秒で寝る。
#[test]
fn does_not_get_sleepy_while_the_pointer_is_on_it() {
    let mut mascot = mascot(0.4);
    live(&mut mascot, 0, 10_000, Some(BRIGHT));
    mascot.pointer_entered(ms(10_000), Point::new(0.0, 0.0));
    live(&mut mascot, 10_020, 60_000, Some(BRIGHT));
    assert_ne!(mascot.state(), State::Sleeping);
    mascot.pointer_left(ms(60_000));
    live(&mut mascot, 60_020, 89_980, Some(BRIGHT));
    assert_ne!(mascot.state(), State::Sleeping);
    live(&mut mascot, 90_000, 90_000, Some(BRIGHT));
    assert_eq!(mascot.state(), State::Sleeping);
}

// ドラッグ中にマウスが外れても、離れたとは扱わず、眠気はたまらないままである。
#[test]
fn leaving_during_a_drag_is_ignored() {
    let mut mascot = mascot(0.4);
    mascot.pointer_entered(ms(0), Point::new(950.0, 530.0));
    mascot.pointer_pressed(Point::new(950.0, 530.0));
    mascot.pointer_dragged(ms(100), Point::new(990.0, 530.0));
    mascot.pointer_left(ms(200));
    mascot.pointer_released(ms(300));
    live(&mut mascot, 500, 60_000, Some(BRIGHT));
    assert_ne!(mascot.state(), State::Sleeping);
}

// 暗い場所が3回続けて検知されると探索モードになり、明るい場所が3回続くと休憩モードに戻る。
#[test]
fn three_polls_in_a_row_switch_the_mode() {
    let mut mascot = mascot(0.99);
    mascot.sense(ms(0), DARK);
    mascot.sense(ms(500), DARK);
    assert_eq!(mascot.mode(), Mode::Rest);
    mascot.sense(ms(1000), DARK);
    assert_eq!(mascot.mode(), Mode::Explore);
    mascot.sense(ms(1500), BRIGHT);
    mascot.sense(ms(2000), BRIGHT);
    assert_eq!(mascot.mode(), Mode::Explore);
    mascot.sense(ms(2500), BRIGHT);
    assert_eq!(mascot.mode(), Mode::Rest);
}

// 途中で明るさが変わると、3回の数え直しになる。
#[test]
fn a_different_poll_starts_the_count_over() {
    let mut mascot = mascot(0.99);
    for (index, color) in [DARK, DARK, BRIGHT, DARK, DARK].into_iter().enumerate() {
        mascot.sense(ms(index as u64 * 500), color);
    }
    assert_eq!(mascot.mode(), Mode::Rest);
    mascot.sense(ms(2500), DARK);
    assert_eq!(mascot.mode(), Mode::Explore);
}

// 明るさの平均が128未満なら暗い場所、128以上なら明るい場所である。
#[test]
fn brightness_below_128_is_dark() {
    let mut dim = mascot(0.99);
    let mut lit = mascot(0.99);
    for index in 0..3 {
        dim.sense(ms(index * 500), ScreenColor::uniform(127.9));
        lit.sense(ms(index * 500), ScreenColor::uniform(128.0));
    }
    assert_eq!(dim.mode(), Mode::Explore);
    assert_eq!(lit.mode(), Mode::Rest);
}

// 探索モードでは、1.5倍の速さで、いちばん明るい方向に寄った目的地へ歩く。
#[test]
fn explore_mode_walks_fast_toward_the_light() {
    let mut mascot = mascot(0.4);
    let right_is_lighter = ScreenColor {
        right: 100.0,
        ..DARK
    };
    live(&mut mascot, 0, 8000, Some(right_is_lighter));
    assert_eq!(mascot.mode(), Mode::Explore);
    assert_eq!(mascot.state(), State::Walking);
    let start = mascot.position();
    run(&mut mascot, 8000, 9000);
    assert!((start.distance_to(mascot.position()) - 67.5).abs() < 2.0);
    run(&mut mascot, 9000, 12_000);
    assert!(mascot.position().distance_to(Point::new(820.0, 384.0)) < 3.0);
}

// 休憩モードに戻ると、0.6倍の速さで歩く。
#[test]
fn rest_mode_after_explore_walks_slowly() {
    let mut mascot = mascot(0.4);
    live(&mut mascot, 0, 1000, Some(DARK));
    live(&mut mascot, 1500, 8000, Some(BRIGHT));
    assert_eq!(mascot.mode(), Mode::Rest);
    assert_eq!(mascot.state(), State::Walking);
    let start = mascot.position();
    run(&mut mascot, 8000, 9000);
    assert!((start.distance_to(mascot.position()) - 27.0).abs() < 2.0);
}

// 探索モードでは、1秒から3秒の待機のあとに歩き始める。
#[test]
fn starts_walking_after_one_to_three_seconds_in_explore_mode() {
    let mut mascot = mascot(0.4);
    live(&mut mascot, 0, 1000, Some(DARK));
    mascot.pointer_pressed(Point::new(950.0, 530.0));
    mascot.pointer_dragged(ms(1100), Point::new(1500.0, 800.0));
    mascot.pointer_released(ms(1200));
    run(&mut mascot, 1200, 1600);
    assert_eq!(mascot.state(), State::Idle);
    run(&mut mascot, 1600, 3380);
    assert_eq!(mascot.state(), State::Idle);
    mascot.frame(ms(3400));
    assert_eq!(mascot.state(), State::Walking);
}

// 探索モードが3分続くと疲れて寝て、ひとりでには起きない。クリックで起こすと、そこからまた3分で寝る。
#[test]
fn explore_mode_tires_the_mascot_after_three_minutes() {
    let mut mascot = mascot(0.4);
    live(&mut mascot, 0, 180_980, Some(DARK));
    assert_ne!(mascot.state(), State::Sleeping);
    live(&mut mascot, 181_000, 600_000, Some(DARK));
    assert_eq!(mascot.state(), State::Sleeping);

    click(&mut mascot, 600_000, Point::new(0.0, 0.0));
    live(&mut mascot, 600_000, 781_880, Some(DARK));
    assert_ne!(mascot.state(), State::Sleeping);
    live(&mut mascot, 781_900, 781_900, Some(DARK));
    assert_eq!(mascot.state(), State::Sleeping);
}

// 休憩モードで寝ているときに暗くなると起きる。待機に戻ってから3分で、疲れてまた寝る。
#[test]
fn darkness_wakes_a_mascot_that_sleeps_in_rest_mode() {
    let mut mascot = mascot(0.4);
    mascot.force_sleep(ms(0));
    live(&mut mascot, 0, 980, Some(DARK));
    assert_eq!(mascot.state(), State::Sleeping);
    live(&mut mascot, 1000, 1000, Some(DARK));
    assert_eq!(mascot.state(), State::Waking);
    live(&mut mascot, 1020, 182_880, Some(DARK));
    assert_ne!(mascot.state(), State::Sleeping);
    live(&mut mascot, 182_900, 182_900, Some(DARK));
    assert_eq!(mascot.state(), State::Sleeping);
}

// 休憩モードに戻ると疲れは消える。探索モードの間は眠気が増えず、入る前の0.5秒分が残る。
#[test]
fn rest_mode_clears_the_fatigue_and_explore_mode_holds_the_sleepiness() {
    let mut mascot = mascot(0.4);
    live(&mut mascot, 0, 100_000, Some(DARK));
    live(&mut mascot, 100_500, 130_980, Some(BRIGHT));
    assert_ne!(mascot.state(), State::Sleeping);
    live(&mut mascot, 131_000, 131_000, Some(BRIGHT));
    assert_eq!(mascot.state(), State::Sleeping);
}

// 歩いている途中で暗い場所に入ると、半分の確率で引き返す。
#[test]
fn half_of_the_time_it_turns_back_on_entering_the_dark() {
    let mut turning = mascot(0.4);
    live(&mut turning, 0, 8000, Some(BRIGHT));
    let before = turning.position();
    live(&mut turning, 8020, 9500, Some(DARK));
    assert!(turning.position().x < before.x);
    let at_switch = turning.position();
    run(&mut turning, 9500, 10_500);
    assert!(turning.position().x > at_switch.x + 30.0);

    let mut keeping = mascot(0.6);
    live(&mut keeping, 0, 10_400, Some(BRIGHT));
    let before = keeping.position();
    live(&mut keeping, 10_420, 11_500, Some(DARK));
    let at_switch = keeping.position();
    assert!(at_switch.x > before.x);
    run(&mut keeping, 11_500, 12_500);
    assert!(keeping.position().x > at_switch.x + 30.0);
}

// 画面が小さくなると、位置が新しい画面の中に収められる。
#[test]
fn a_smaller_screen_keeps_the_mascot_inside() {
    let mut mascot = mascot(0.4);
    mascot.set_screen_size(Size::new(800.0, 400.0));
    assert_eq!(mascot.position(), Point::new(680.0, 280.0));
}

// 入った時刻と同じ時刻の動きでは、速さを測らない。
#[test]
fn a_move_at_the_same_instant_as_the_enter_does_not_count_as_fast() {
    let mut mascot = mascot(0.4);
    mascot.pointer_entered(ms(1000), Point::new(900.0, 530.0));
    mascot.pointer_moved(ms(1000), Point::new(950.0, 530.0));
    mascot.pointer_moved(ms(2000), Point::new(951.0, 530.0));
    assert_eq!(mascot.state(), State::Happy);
}

// 引き返すのは、乱数が0.5未満のときだけである。
#[test]
fn a_random_number_of_exactly_a_half_does_not_turn_back() {
    let script = Script(vec![0.4, 0.4, 0.0, 0.4, 0.4, 0.5]);
    let mut mascot = Mascot::new(Size::new(1920.0, 1080.0), script);
    for time in (0..=3400).step_by(STEP) {
        mascot.frame(ms(time));
    }
    for time in [3500, 4000, 4500] {
        mascot.frame(ms(time));
        mascot.sense(ms(time), DARK);
    }
    assert_eq!(mascot.mode(), Mode::Explore);
    let at_switch = mascot.position();
    for time in (4500..=5500).step_by(STEP) {
        mascot.frame(ms(time));
    }
    assert!(mascot.position().x < at_switch.x - 30.0);
}
