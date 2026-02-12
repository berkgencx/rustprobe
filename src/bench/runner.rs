use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::{Client, Method};
use serde::Serialize;
use tokio::sync::Semaphore;

use super::stats::LatencyStats;
use crate::output::TableRender;

#[derive(Serialize)]
pub struct BenchResults {
    pub url: String,
    pub total_requests: usize,
    pub successful: usize,
    pub failed: usize,
    pub total_time_ms: u64,
    pub rps: f64,
    pub latency: LatencySummary,
    pub status_codes: HashMap<u16, usize>,
}

#[derive(Serialize)]
pub struct LatencySummary {
    pub min_ms: f64,
    pub max_ms: f64,
    pub mean_ms: f64,
    pub median_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
}

pub async fn execute(
    url: &str,
    total: usize,
    concurrency: usize,
    method: &str,
    timeout_secs: u64,
    body: Option<String>,
    headers: Vec<(String, String)>,
) -> Result<BenchResults> {
    let client = Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()?;

    let method: Method = method.parse()?;
    let semaphore = Arc::new(Semaphore::new(concurrency));
    let body = body.map(Arc::new);
    let headers = Arc::new(headers);

    let pb = ProgressBar::new(total as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{bar:40.cyan/blue}] {pos}/{len} ({eta})")
            .unwrap()
            .progress_chars("=> "),
    );

    let start = Instant::now();
    let mut handles = Vec::with_capacity(total);

    for _ in 0..total {
        let client = client.clone();
        let sem = semaphore.clone();
        let url = url.to_string();
        let method = method.clone();
        let body = body.clone();
        let headers = headers.clone();
        let pb = pb.clone();

        handles.push(tokio::spawn(async move {
            let _permit = sem.acquire().await.unwrap();
            let result = send_request(&client, &url, method, body, &headers).await;
            pb.inc(1);
            result
        }));
    }

    let mut latencies = Vec::with_capacity(total);
    let mut status_codes = HashMap::new();
    let mut successful = 0usize;
    let mut failed = 0usize;

    for handle in handles {
        match handle.await {
            Ok((Some(status), latency)) => {
                successful += 1;
                latencies.push(latency);
                *status_codes.entry(status).or_insert(0) += 1;
            }
            Ok((None, latency)) => {
                failed += 1;
                latencies.push(latency);
            }
            Err(_) => {
                failed += 1;
            }
        }
    }

    pb.finish_and_clear();

    let total_time = start.elapsed();
    let rps = successful as f64 / total_time.as_secs_f64();

    let latency = LatencyStats::compute(&mut latencies)
        .map(|s| LatencySummary {
            min_ms: s.min.as_secs_f64() * 1000.0,
            max_ms: s.max.as_secs_f64() * 1000.0,
            mean_ms: s.mean.as_secs_f64() * 1000.0,
            median_ms: s.median.as_secs_f64() * 1000.0,
            p95_ms: s.p95.as_secs_f64() * 1000.0,
            p99_ms: s.p99.as_secs_f64() * 1000.0,
        })
        .unwrap_or(LatencySummary {
            min_ms: 0.0,
            max_ms: 0.0,
            mean_ms: 0.0,
            median_ms: 0.0,
            p95_ms: 0.0,
            p99_ms: 0.0,
        });

    Ok(BenchResults {
        url: url.to_string(),
        total_requests: total,
        successful,
        failed,
        total_time_ms: total_time.as_millis() as u64,
        rps,
        latency,
        status_codes,
    })
}

async fn send_request(
    client: &Client,
    url: &str,
    method: Method,
    body: Option<Arc<String>>,
    headers: &[(String, String)],
) -> (Option<u16>, Duration) {
    let start = Instant::now();
    let mut builder = client.request(method, url);

    for (k, v) in headers {
        builder = builder.header(k.as_str(), v.as_str());
    }

    if let Some(ref b) = body {
        builder = builder.body(b.as_ref().clone());
    }

    let status = builder.send().await.ok().map(|r| r.status().as_u16());
    (status, start.elapsed())
}

impl TableRender for BenchResults {
    fn print_table(&self) {
        println!("{}", "  Summary".bold());
        println!("  Total time:   {}ms", self.total_time_ms);
        println!(
            "  Requests:     {} total, {} ok, {} failed",
            self.total_requests,
            self.successful.to_string().green(),
            if self.failed > 0 {
                self.failed.to_string().red().to_string()
            } else {
                "0".into()
            },
        );
        println!("  RPS:          {:.2}", self.rps);

        println!("\n{}", "  Latency".bold());
        println!("  Min:          {:.2}ms", self.latency.min_ms);
        println!("  Max:          {:.2}ms", self.latency.max_ms);
        println!("  Mean:         {:.2}ms", self.latency.mean_ms);
        println!("  Median:       {:.2}ms", self.latency.median_ms);
        println!("  P95:          {:.2}ms", self.latency.p95_ms);
        println!("  P99:          {:.2}ms", self.latency.p99_ms);

        if !self.status_codes.is_empty() {
            println!("\n{}", "  Status Codes".bold());
            let mut codes: Vec<_> = self.status_codes.iter().collect();
            codes.sort_by_key(|(k, _)| *k);
            for (code, count) in codes {
                println!("  {code}: {count}");
            }
        }
    }
}
