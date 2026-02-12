use std::time::Duration;

pub struct LatencyStats {
    pub min: Duration,
    pub max: Duration,
    pub mean: Duration,
    pub median: Duration,
    pub p95: Duration,
    pub p99: Duration,
}

impl LatencyStats {
    pub fn compute(durations: &mut [Duration]) -> Option<Self> {
        if durations.is_empty() {
            return None;
        }

        durations.sort();
        let len = durations.len();
        let sum: Duration = durations.iter().sum();

        Some(Self {
            min: durations[0],
            max: durations[len - 1],
            mean: sum / len as u32,
            median: durations[len / 2],
            p95: durations[percentile_idx(len, 95)],
            p99: durations[percentile_idx(len, 99)],
        })
    }
}

fn percentile_idx(len: usize, pct: usize) -> usize {
    ((len as f64 * pct as f64 / 100.0).ceil() as usize)
        .saturating_sub(1)
        .min(len - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_basic_stats() {
        let mut durations: Vec<Duration> = (1..=100).map(Duration::from_millis).collect();
        let stats = LatencyStats::compute(&mut durations).unwrap();

        assert_eq!(stats.min, Duration::from_millis(1));
        assert_eq!(stats.max, Duration::from_millis(100));
    }

    #[test]
    fn handles_empty_input() {
        assert!(LatencyStats::compute(&mut []).is_none());
    }

    #[test]
    fn handles_single_value() {
        let mut d = vec![Duration::from_millis(42)];
        let stats = LatencyStats::compute(&mut d).unwrap();
        assert_eq!(stats.min, stats.max);
        assert_eq!(stats.min, Duration::from_millis(42));
    }

    #[test]
    fn percentile_indices() {
        assert_eq!(percentile_idx(100, 95), 94);
        assert_eq!(percentile_idx(100, 99), 98);
        assert_eq!(percentile_idx(1, 99), 0);
    }
}
