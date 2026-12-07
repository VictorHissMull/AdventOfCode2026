use tracing_subscriber::{EnvFilter, fmt::format::FmtSpan};

/// Installs the global subscriber automatically at startup (before `main` and before tests).
#[ctor::ctor(unsafe)]
fn init() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_span_events(FmtSpan::ENTER | FmtSpan::CLOSE)
        .with_test_writer()
        .try_init();
}

#[allow(unused_imports)]
pub mod prelude {
    pub use trace_macro::trace;
    pub use tracing::{debug, error, info, trace as trace_event, warn};
}
