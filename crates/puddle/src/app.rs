use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use freya::{prelude::*, winit::dpi::LogicalPosition};
use puddle_core::{Figure, Load, Mascot, Mode, Pace, Point, Random, Work};

use crate::{
    draw::{draw, snore_typeface},
    screen::{self, Screen},
    watch::{self, CpuMeter, Marks, timed},
};

const SENSE_INTERVAL: Duration = Duration::from_millis(500);
const SCREEN_CHECK_INTERVAL: Duration = Duration::from_secs(5);
const LOAD_PERIOD: Duration = Duration::from_secs(60);
const FRAMES_PER_SECOND: u32 = 30;
const FRAME_INTERVAL: Duration = Duration::from_secs(1)
    .checked_div(FRAMES_PER_SECOND)
    .unwrap();
const FORCE_SLEEP_KEY: &str = "s";

pub(crate) struct Puddle {
    pub(crate) screen: Rc<Cell<Option<Screen>>>,
    pub(crate) marks: Arc<Marks>,
}

#[derive(Clone, PartialEq)]
struct Scene {
    figure: Figure,
    mode: Mode,
}

struct Dice(fastrand::Rng);

impl Random for Dice {
    fn unit(&mut self) -> f64 {
        self.0.f64()
    }
}

#[derive(Clone)]
struct Life {
    mascot: Rc<RefCell<Mascot<Dice>>>,
    screen: Rc<Cell<Option<Screen>>>,
    load: Rc<RefCell<Load>>,
    marks: Arc<Marks>,
    born: Instant,
}

impl Life {
    fn new(screen: Rc<Cell<Option<Screen>>>, marks: Arc<Marks>) -> Self {
        let size = screen.get().unwrap_or_default().size;
        Self {
            mascot: Rc::new(RefCell::new(Mascot::new(size, Dice(fastrand::Rng::new())))),
            screen,
            load: Rc::new(RefCell::new(Load::new(LOAD_PERIOD))),
            marks,
            born: Instant::now(),
        }
    }

    fn now(&self) -> Duration {
        self.born.elapsed()
    }

    fn screen(&self) -> Screen {
        self.screen.get().unwrap_or_default()
    }

    fn on_screen(&self, in_window: CursorPoint) -> Point {
        screen::cursor(self.screen().scale).unwrap_or_else(|| {
            let corner = self.mascot.borrow().position();
            Point::new(corner.x + in_window.x, corner.y + in_window.y)
        })
    }

    fn act(&self, action: impl FnOnce(&mut Mascot<Dice>, Duration)) {
        action(&mut self.mascot.borrow_mut(), self.now());
    }

    async fn run(self, mut scene: State<Option<Scene>>) {
        let ticker = RenderingTicker::get();
        let window = Platform::get().current_window();
        let mut placed = None;
        let mut known_screen = self.screen();
        let mut next_sense = Duration::ZERO;
        let mut next_screen_check = Duration::ZERO;
        let mut cpu = CpuMeter::start();
        let mut pace = Pace::new(FRAME_INTERVAL);
        loop {
            self.marks.requested();
            window.request_redraw();
            ticker.tick().await;
            self.marks.ticked();
            timer(pace.rest(self.now())).await;
            let now = self.now();
            let report = self.load.borrow_mut().frame(now);
            if let Some(report) = report {
                watch::log_load(&report, &mut cpu);
            }
            if now >= next_screen_check {
                next_screen_check = now + SCREEN_CHECK_INTERVAL;
                self.check_screen();
            }
            let mut mascot = self.mascot.borrow_mut();
            if self.screen() != known_screen {
                known_screen = self.screen();
                mascot.set_screen_size(known_screen.size);
            }
            if now >= next_sense {
                next_sense = now + SENSE_INTERVAL;
                let color = timed(&self.load, Work::Sense, || {
                    screen::color_around(mascot.position(), known_screen.scale)
                });
                mascot.sense(now, color);
            }
            if let Some(cursor) = screen::cursor(known_screen.scale) {
                mascot.pointer_dragged(now, cursor);
            }
            let figure = timed(&self.load, Work::Step, || mascot.frame(now));
            if placed != Some(mascot.position()) {
                placed = Some(mascot.position());
                self.place_window(mascot.position());
            }
            scene.set(Some(Scene {
                figure,
                mode: mascot.mode(),
            }));
        }
    }

    fn check_screen(&self) {
        let screen = Rc::clone(&self.screen);
        Platform::get().with_window(Platform::window_id(), move |window| {
            if let Some(monitor) = window.current_monitor() {
                screen.set(Some(Screen::of(&monitor)));
            }
        });
    }

    fn place_window(&self, position: Point) {
        let load = Rc::clone(&self.load);
        let marks = Arc::clone(&self.marks);
        Platform::get().with_window(Platform::window_id(), move |window| {
            marks.placed();
            timed(&load, Work::Place, || {
                window.set_outer_position(LogicalPosition::new(position.x, position.y));
            });
        });
    }
}

impl App for Puddle {
    fn render(&self) -> impl IntoElement {
        let life = use_hook(|| Life::new(Rc::clone(&self.screen), Arc::clone(&self.marks)));
        let load = Rc::clone(&life.load);
        let typeface = use_hook(snore_typeface);
        let scene = use_state(|| None::<Scene>);
        use_hook(|| {
            spawn(life.clone().run(scene));
        });
        let shown = scene.read().clone();
        let (entering, moving, leaving, pressing, dragging, releasing, typing) = (
            life.clone(),
            life.clone(),
            life.clone(),
            life.clone(),
            life.clone(),
            life.clone(),
            life,
        );
        rect()
            .expanded()
            .background(RenderCallback::new(move |context| {
                let origin = context.origin;
                if let (RenderTarget::Background { canvas, .. }, Some(scene)) =
                    (&mut context.target, &shown)
                {
                    canvas.save();
                    canvas.translate((origin.x, origin.y));
                    timed(&load, Work::Draw, || {
                        draw(canvas, &scene.figure, scene.mode, typeface.as_ref());
                    });
                    canvas.restore();
                }
            }))
            .on_pointer_enter(move |event: Event<PointerEventData>| {
                let at = entering.on_screen(event.element_location());
                entering.act(|mascot, now| mascot.pointer_entered(now, at));
            })
            .on_pointer_move(move |event: Event<PointerEventData>| {
                let at = moving.on_screen(event.element_location());
                moving.act(|mascot, now| mascot.pointer_moved(now, at));
            })
            .on_pointer_leave(move |_| leaving.act(|mascot, now| mascot.pointer_left(now)))
            .on_pointer_down(move |event: Event<PointerEventData>| {
                let at = pressing.on_screen(event.element_location());
                pressing.act(|mascot, _| mascot.pointer_pressed(at));
            })
            .on_global_pointer_move(move |event: Event<PointerEventData>| {
                let at = dragging.on_screen(event.element_location());
                dragging.act(|mascot, now| mascot.pointer_dragged(now, at));
            })
            .on_global_pointer_up(move |_| {
                releasing.act(|mascot, now| mascot.pointer_released(now));
            })
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                if event.key == Key::Character(FORCE_SLEEP_KEY.into()) {
                    typing.act(|mascot, now| mascot.force_sleep(now));
                }
            })
    }
}
