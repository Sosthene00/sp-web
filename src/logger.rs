use std::sync::Once;
use log::LevelFilter;

static INIT_LOGGER_ONCE: Once = Once::new();

pub fn init_logger(level: LevelFilter, _show_dependency_logs: bool) {
    INIT_LOGGER_ONCE.call_once(|| {
        // WASM: Use console_log for browser console output
        console_log::init_with_level(level.to_level().unwrap_or(log::Level::Info)).ok();
    });
}

pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
    Off,
}

impl From<LogLevel> for LevelFilter {
    fn from(value: LogLevel) -> Self {
        match value {
            LogLevel::Debug => LevelFilter::Debug,
            LogLevel::Info => LevelFilter::Info,
            LogLevel::Warn => LevelFilter::Warn,
            LogLevel::Error => LevelFilter::Error,
            LogLevel::Off => LevelFilter::Off,
        }
    }
}
