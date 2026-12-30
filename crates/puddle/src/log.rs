use std::{
    env,
    fs::{self, File, OpenOptions},
    panic,
    path::PathBuf,
    sync::Mutex,
};

use tracing::Level;
use tracing_subscriber::{filter::Targets, fmt, layer::SubscriberExt, util::SubscriberInitExt};

const OWN_TARGET: &str = "puddle";
const DIRECTORY_NAME: &str = "puddle";
const FILE_NAME: &str = "puddle.log";
const OLD_FILE_NAME: &str = "puddle.old.log";
const MAX_BYTES: u64 = 1_000_000;

pub(crate) fn start() {
    let Some(file) = open() else {
        return;
    };
    let lines = fmt::layer().with_writer(Mutex::new(file)).with_ansi(false);
    let levels = Targets::new()
        .with_default(Level::WARN)
        .with_target(OWN_TARGET, Level::INFO);
    let started = tracing_subscriber::registry()
        .with(lines)
        .with(levels)
        .try_init();
    if started.is_err() {
        return;
    }
    log_panics();
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "puddle started");
}

fn directory() -> PathBuf {
    env::var_os("LOCALAPPDATA")
        .map_or_else(env::temp_dir, PathBuf::from)
        .join(DIRECTORY_NAME)
}

fn open() -> Option<File> {
    let directory = directory();
    fs::create_dir_all(&directory).ok()?;
    let path = directory.join(FILE_NAME);
    if fs::metadata(&path).is_ok_and(|file| file.len() > MAX_BYTES) {
        let _ = fs::rename(&path, directory.join(OLD_FILE_NAME));
    }
    OpenOptions::new().create(true).append(true).open(path).ok()
}

fn log_panics() {
    let default = panic::take_hook();
    panic::set_hook(Box::new(move |panic| {
        tracing::error!("{panic}");
        default(panic);
    }));
}
