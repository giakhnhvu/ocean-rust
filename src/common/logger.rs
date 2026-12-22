use std::env;

use tracing_subscriber::layer::Layer;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{
  fmt::time::ChronoLocal,
  layer::SubscriberExt,
  util::SubscriberInitExt,
  EnvFilter,
};

pub fn init_logger() -> WorkerGuard {
  let default_level = if cfg!(debug_assertions) {
    "debug"
  } else {
    "info"
  };

  let level = env::var("LOG_LEVEL")
    .ok()
    .filter(|level| !level.trim().is_empty())
    .unwrap_or_else(|| default_level.to_string());

  let filter = EnvFilter::try_new(level)
    .unwrap_or_else(|_| EnvFilter::new(default_level));

  let file_appender = tracing_rolling_file::RollingFileAppenderBase::builder()
    .filename("error.log".to_string())
    .max_filecount(5)
    .condition_max_file_size(5 * 1024 * 1024)
    .build()
    .expect("Failed to initialize error log");

  let (file_writer, guard) = file_appender.get_non_blocking_appender();

  let timer = ChronoLocal::new(
    "%Y-%m-%dT%H:%M:%S%.3f".to_string()
  );

  let console_layer = tracing_subscriber::fmt::layer()
    .with_timer(timer.clone())
    .with_target(true)
    .with_ansi(true);

  let file_layer = tracing_subscriber::fmt::layer()
    .with_timer(timer)
    .with_target(true)
    .with_ansi(false)
    .with_writer(file_writer)
    .with_filter(tracing_subscriber::filter::LevelFilter::ERROR);

  tracing_subscriber::registry()
    .with(filter)
    .with(console_layer)
    .with(file_layer)
    .init();

  guard
}
