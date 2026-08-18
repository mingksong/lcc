pub mod adapters;
pub mod blocks;
pub mod compact;
pub mod dateutil;
pub mod init;
pub mod pricing;
pub mod render;
pub mod report;
pub mod subscription;
pub mod types;

pub use pricing::{cost, PriceOrigin, PriceTable};
pub use report::{cache_flag, Period};
pub use subscription::{days_in_month, delta, slice, sub, Config};
pub use types::{Source, TokenBucket};

/// One watch frame: reload fixture, redraw the monthly table. No sleep.
pub fn tick(fixture: &std::path::Path) -> anyhow::Result<String> {
    let cfg = subscription::Config::load(None).unwrap_or_else(|_| subscription::Config::bundled());
    let fx = subscription::Fixture::load(fixture)?;
    let today = adapters::display_tz().today();
    report::render_with(
        &cfg,
        &fx,
        report::Period::Monthly,
        None,
        &report::Filter::none(),
        today,
        render::Style::wide_box(),
    )
}
