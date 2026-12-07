use trace_macro::trace;
use tracing_subscriber::{fmt::format::FmtSpan, EnvFilter};

#[trace]
fn solve(input: &str) -> usize {
    input.lines().count()
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_span_events(FmtSpan::ENTER | FmtSpan::CLOSE)
        .init();

    solve("a\nb\nc");
}
