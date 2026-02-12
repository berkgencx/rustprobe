use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use colored::Colorize;
use comfy_table::{presets::UTF8_FULL, ContentArrangement, Table};
use indicatif::{ProgressBar, ProgressStyle};
use serde::Serialize;
use tokio::net::TcpStream;
use tokio::sync::Semaphore;

use super::ports;
use crate::output::TableRender;

#[derive(Serialize)]
pub struct ScanResults {
    pub target: String,
    pub total_scanned: usize,
    pub open_ports: Vec<PortResult>,
    pub elapsed_ms: u64,
}

#[derive(Serialize)]
pub struct PortResult {
    pub port: u16,
    pub service: Option<String>,
    pub latency_ms: u64,
}

pub async fn scan(
    target: &str,
    port_list: Vec<u16>,
    concurrency: usize,
    timeout_ms: u64,
) -> Result<ScanResults> {
    let total = port_list.len();
    let semaphore = Arc::new(Semaphore::new(concurrency));
    let timeout = Duration::from_millis(timeout_ms);

    let pb = ProgressBar::new(total as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{bar:40.cyan/blue}] {pos}/{len} ({eta})")
            .unwrap()
            .progress_chars("=> "),
    );

    let start = Instant::now();
    let mut handles = Vec::with_capacity(total);

    for port in port_list {
        let sem = semaphore.clone();
        let target = target.to_string();
        let pb = pb.clone();

        handles.push(tokio::spawn(async move {
            let _permit = sem.acquire().await.unwrap();
            let result = probe(&target, port, timeout).await;
            pb.inc(1);
            result
        }));
    }

    let mut open_ports = Vec::new();
    for handle in handles {
        if let Ok(Some(result)) = handle.await {
            open_ports.push(result);
        }
    }

    pb.finish_and_clear();
    open_ports.sort_by_key(|p| p.port);

    Ok(ScanResults {
        target: target.to_string(),
        total_scanned: total,
        open_ports,
        elapsed_ms: start.elapsed().as_millis() as u64,
    })
}

async fn probe(target: &str, port: u16, timeout: Duration) -> Option<PortResult> {
    let addr = format!("{target}:{port}");
    let start = Instant::now();

    match tokio::time::timeout(timeout, TcpStream::connect(&addr)).await {
        Ok(Ok(_)) => Some(PortResult {
            port,
            service: ports::identify(port).map(String::from),
            latency_ms: start.elapsed().as_millis() as u64,
        }),
        _ => None,
    }
}

impl TableRender for ScanResults {
    fn print_table(&self) {
        if self.open_ports.is_empty() {
            println!("No open ports found on {}", self.target);
            return;
        }

        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(vec!["Port", "Service", "Latency"]);

        for p in &self.open_ports {
            let service = p.service.as_deref().unwrap_or("unknown");
            table.add_row(vec![
                p.port.to_string(),
                service.to_string(),
                format!("{}ms", p.latency_ms),
            ]);
        }

        println!("{table}");
        println!(
            "\n{} open port(s) on {} (scanned {} in {}ms)",
            self.open_ports.len().to_string().green(),
            self.target,
            self.total_scanned,
            self.elapsed_ms,
        );
    }
}
