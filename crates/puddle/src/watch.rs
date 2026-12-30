use std::{
    cell::RefCell,
    sync::{
        Arc,
        atomic::{AtomicIsize, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use freya::winit::window::Window;
use freya_winit::plugins::{FreyaPlugin, PluginEvent, PluginHandle};
use puddle_core::{BrokenLink, FrameMarks, Load, LoadReport, Pulse, StallWatch, Work, WorkLoad};

const STALL_LIMIT: Duration = Duration::from_secs(1);
const CHECK_INTERVAL: Duration = Duration::from_millis(250);
const THREAD_NAME: &str = "frame-watch";
const PLUGIN_ID: &str = "puddle-frame-marks";

#[derive(Default)]
pub(crate) struct Marks {
    clock: AtomicU64,
    requested: AtomicU64,
    redrawn: AtomicU64,
    ticked: AtomicU64,
    placed: AtomicU64,
    window: AtomicIsize,
}

impl Marks {
    pub(crate) fn requested(&self) {
        self.stamp(&self.requested);
    }

    pub(crate) fn ticked(&self) {
        self.stamp(&self.ticked);
    }

    pub(crate) fn placed(&self) {
        self.stamp(&self.placed);
    }

    fn redrawn(&self) {
        self.stamp(&self.redrawn);
    }

    fn drawn_in(&self, window: &Window) {
        self.window
            .store(os::handle_of(window).unwrap_or(0), Ordering::Relaxed);
    }

    fn ask_for_redraw_again(&self, link: BrokenLink) {
        if link == BrokenLink::Redraw {
            os::ask_for_paint(self.window.load(Ordering::Relaxed));
        }
    }

    fn stamp(&self, mark: &AtomicU64) {
        let now = self.clock.fetch_add(1, Ordering::Relaxed) + 1;
        mark.store(now, Ordering::Relaxed);
    }

    fn frame(&self) -> FrameMarks {
        FrameMarks {
            requested: self.requested.load(Ordering::Relaxed),
            redrawn: self.redrawn.load(Ordering::Relaxed),
            ticked: self.ticked.load(Ordering::Relaxed),
        }
    }
}

pub(crate) struct MarksPlugin(pub(crate) Arc<Marks>);

impl FreyaPlugin for MarksPlugin {
    fn plugin_id(&self) -> &'static str {
        PLUGIN_ID
    }

    fn on_event(&mut self, event: &mut PluginEvent, _handle: PluginHandle) {
        match event {
            PluginEvent::AfterRedraw { .. } => self.0.redrawn(),
            PluginEvent::WindowCreated {
                window,
                graphics_driver,
                gpu_name,
                ..
            }
            | PluginEvent::GraphicsDriverChanged {
                window,
                graphics_driver,
                gpu_name,
            } => {
                self.0.drawn_in(window);
                tracing::info!(driver = *graphics_driver, gpu = ?gpu_name, "graphics driver");
            }
            _ => {}
        }
    }
}

pub(crate) fn start(marks: Arc<Marks>) {
    let spawned = thread::Builder::new()
        .name(THREAD_NAME.into())
        .spawn(move || watch(&marks));
    if let Err(error) = spawned {
        tracing::warn!(%error, "the frame watch did not start");
    }
}

fn watch(marks: &Marks) {
    let born = Instant::now();
    let mut watch = StallWatch::new(STALL_LIMIT);
    loop {
        thread::sleep(CHECK_INTERVAL);
        match watch.observe(born.elapsed(), marks.frame()) {
            Some(Pulse::Stalled { link, marks: at }) => {
                tracing::warn!(
                    broken = ?link,
                    requested = at.requested,
                    redrawn = at.redrawn,
                    ticked = at.ticked,
                    placed = marks.placed.load(Ordering::Relaxed),
                    "the frame loop stopped"
                );
                marks.ask_for_redraw_again(link);
            }
            Some(Pulse::StillStalled { link }) => marks.ask_for_redraw_again(link),
            Some(Pulse::Resumed { after }) => {
                tracing::info!(?after, "the frame loop moved again");
            }
            None => {}
        }
    }
}

pub(crate) fn timed<T>(load: &RefCell<Load>, work: Work, run: impl FnOnce() -> T) -> T {
    let started = Instant::now();
    let result = run();
    load.borrow_mut().spent(work, started.elapsed());
    result
}

pub(crate) struct CpuMeter {
    last: Option<Duration>,
}

impl CpuMeter {
    pub(crate) fn start() -> Self {
        Self {
            last: os::cpu_time(),
        }
    }

    fn lap(&mut self) -> Option<Duration> {
        let now = os::cpu_time()?;
        let last = self.last.replace(now)?;
        Some(now.saturating_sub(last))
    }
}

pub(crate) fn log_load(report: &LoadReport, cpu: &mut CpuMeter) {
    tracing::info!(
        frames = report.frames,
        longest_gap = ?report.longest_gap,
        cpu = ?cpu.lap(),
        sense = %Spent(report.work(Work::Sense)),
        step = %Spent(report.work(Work::Step)),
        place = %Spent(report.work(Work::Place)),
        draw = %Spent(report.work(Work::Draw)),
        "load"
    );
}

struct Spent(WorkLoad);

impl std::fmt::Display for Spent {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let WorkLoad {
            count,
            total,
            longest,
        } = self.0;
        write!(formatter, "{count}x/{total:?}/max {longest:?}")
    }
}

#[cfg(windows)]
mod os {
    use std::time::Duration;

    use freya::winit::{
        raw_window_handle::{HasWindowHandle, RawWindowHandle},
        window::Window,
    };
    use windows::Win32::{
        Foundation::{FILETIME, HWND},
        Graphics::Gdi::{RDW_INTERNALPAINT, RedrawWindow},
        System::Threading::{GetCurrentProcess, GetProcessTimes},
    };

    const NANOS_PER_TICK: u64 = 100;

    pub(super) fn cpu_time() -> Option<Duration> {
        let (mut created, mut exited, mut kernel, mut user) = (
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
        );
        unsafe {
            GetProcessTimes(
                GetCurrentProcess(),
                &raw mut created,
                &raw mut exited,
                &raw mut kernel,
                &raw mut user,
            )
        }
        .ok()?;
        Some(Duration::from_nanos(
            (ticks(kernel) + ticks(user)) * NANOS_PER_TICK,
        ))
    }

    fn ticks(time: FILETIME) -> u64 {
        (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
    }

    pub(super) fn handle_of(window: &Window) -> Option<isize> {
        match window.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
            _ => None,
        }
    }

    pub(super) fn ask_for_paint(window: isize) {
        if window == 0 {
            return;
        }
        let painted =
            unsafe { RedrawWindow(Some(HWND(window as _)), None, None, RDW_INTERNALPAINT) };
        if !painted.as_bool() {
            tracing::warn!("the window did not take the request to paint again");
        }
    }
}

#[cfg(not(windows))]
mod os {
    use std::time::Duration;

    pub(super) fn cpu_time() -> Option<Duration> {
        None
    }

    pub(super) fn handle_of(_window: &freya::winit::window::Window) -> Option<isize> {
        None
    }

    pub(super) fn ask_for_paint(_window: isize) {}
}
