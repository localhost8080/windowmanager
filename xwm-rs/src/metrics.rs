//! Event latency measurement. Disabled by default, cheap when enabled.

use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Metrics {
    pub enabled: bool,
    samples: HashMap<&'static str, Vec<Duration>>,
}

impl Metrics {
    pub fn start(&self) -> Option<Instant> {
        self.enabled.then(Instant::now)
    }

    pub fn record(&mut self, kind: &'static str, started: Option<Instant>) {
        if let Some(t) = started {
            self.samples.entry(kind).or_default().push(t.elapsed());
        }
    }

    /// Returns (count, p50, p99) for one kind of event.
    pub fn summary(&self, kind: &str) -> Option<(usize, Duration, Duration)> {
        let mut data = self.samples.get(kind)?.clone();
        data.sort();
        let n = data.len();
        Some((n, data[n / 2], data[(n as f32 * 0.99) as usize % n]))
    }
}
