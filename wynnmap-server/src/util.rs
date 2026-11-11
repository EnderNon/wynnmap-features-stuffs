use std::time::Duration;

use jiff::{Timestamp, fmt::rfc2822::DateTimePrinter};

use crate::config::Config;

/// Format a date into the format that http headers expect which is rfc 2822 with "+0000" replaced to "GMT"
pub fn header_date(dt: impl Into<Timestamp>) -> String {
    let dt = dt.into();

    DateTimePrinter::new()
        .timestamp_to_rfc9110_string(&dt)
        .unwrap_or_default()
}

pub fn user_agent_from_conf(config: &Config) -> String {
    format!(
        "{}/{} ({})",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        config.client.ua_contact
    )
}

pub fn reqwest_client_from_conf(config: &Config) -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(user_agent_from_conf(config))
        .gzip(true)
        .brotli(true)
        .zstd(true)
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(10))
        .build()
        .unwrap()
}
