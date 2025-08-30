use tracing_subscriber::{
    fmt, prelude::*, registry, EnvFilter
};


pub fn setup_logging() {
    let console_layer = fmt::layer()
        .with_level(true) 
        .with_target(false)
        .with_thread_ids(false)
        .json();

    let filter_layer = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    registry()
        .with(console_layer)
        .with(filter_layer)
        .init();
}

