use std::time::{Duration, Instant};

use colored::Colorize;
use comfy_table::{presets::UTF8_FULL, ContentArrangement, Table};
use serde::Serialize;
use tokio::net::TcpStream;

use super::config::{Endpoint, EndpointType};
use crate::output::TableRender;

#[derive(Serialize)]
pub struct CheckResults {
    pub timestamp: String,
    pub checks: Vec<CheckResult>,
}

#[derive(Serialize, Clone)]
pub struct CheckResult {
    pub name: String,
    pub is_up: bool,
    pub latency_ms: u64,
    pub status_code: Option<u16>,
    pub error: Option<String>,
}

pub async fn check_all(endpoints: &[Endpoint]) -> CheckResults {
    let mut handles = Vec::new();

    for endpoint in endpoints {
        let ep = endpoint.clone();
        handles.push(tokio::spawn(async move { check_one(&ep).await }));
    }

    let mut checks = Vec::new();
    for handle in handles {
        if let Ok(result) = handle.await {
            checks.push(result);
        }
    }

    CheckResults {
        timestamp: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        checks,
    }
}

async fn check_one(endpoint: &Endpoint) -> CheckResult {
    let timeout = Duration::from_secs(endpoint.timeout);
    match endpoint.endpoint_type {
        EndpointType::Http => check_http(endpoint, timeout).await,
        EndpointType::Tcp => check_tcp(endpoint, timeout).await,
    }
}

async fn check_http(endpoint: &Endpoint, timeout: Duration) -> CheckResult {
    let url = match &endpoint.url {
        Some(u) => u.clone(),
        None => {
            return CheckResult {
                name: endpoint.name.clone(),
                is_up: false,
                latency_ms: 0,
                status_code: None,
                error: Some("missing url field".into()),
            };
        }
    };

    let client = reqwest::Client::builder()
        .timeout(timeout)
        .build()
        .unwrap();

    let start = Instant::now();
    match client.get(&url).send().await {
        Ok(resp) => {
            let status = resp.status().as_u16();
            CheckResult {
                name: endpoint.name.clone(),
                is_up: status == endpoint.expected_status,
                latency_ms: start.elapsed().as_millis() as u64,
                status_code: Some(status),
                error: None,
            }
        }
        Err(e) => CheckResult {
            name: endpoint.name.clone(),
            is_up: false,
            latency_ms: start.elapsed().as_millis() as u64,
            status_code: None,
            error: Some(e.to_string()),
        },
    }
}

async fn check_tcp(endpoint: &Endpoint, timeout: Duration) -> CheckResult {
    let host = endpoint.host.as_deref().unwrap_or("localhost");
    let port = endpoint.port.unwrap_or(80);
    let addr = format!("{host}:{port}");

    let start = Instant::now();
    match tokio::time::timeout(timeout, TcpStream::connect(&addr)).await {
        Ok(Ok(_)) => CheckResult {
            name: endpoint.name.clone(),
            is_up: true,
            latency_ms: start.elapsed().as_millis() as u64,
            status_code: None,
            error: None,
        },
        Ok(Err(e)) => CheckResult {
            name: endpoint.name.clone(),
            is_up: false,
            latency_ms: start.elapsed().as_millis() as u64,
            status_code: None,
            error: Some(e.to_string()),
        },
        Err(_) => CheckResult {
            name: endpoint.name.clone(),
            is_up: false,
            latency_ms: timeout.as_millis() as u64,
            status_code: None,
            error: Some("connection timed out".into()),
        },
    }
}

impl TableRender for CheckResults {
    fn print_table(&self) {
        println!("{}", format!("  Health Check — {}", self.timestamp).bold());
        println!();

        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(vec!["Endpoint", "Status", "Latency", "Code", "Error"]);

        for check in &self.checks {
            let status = if check.is_up {
                "UP".green().to_string()
            } else {
                "DOWN".red().to_string()
            };

            let code = check
                .status_code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "-".into());

            let error = check.error.as_deref().unwrap_or("-");

            table.add_row(vec![
                &check.name,
                &status,
                &format!("{}ms", check.latency_ms),
                &code,
                error,
            ]);
        }

        println!("{table}");
    }
}
