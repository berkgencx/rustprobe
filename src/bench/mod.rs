mod runner;
mod stats;

use anyhow::Result;
use crate::cli::OutputFormat;
use crate::output;

pub async fn run(
    url: &str,
    total: usize,
    concurrency: usize,
    method: &str,
    timeout_secs: u64,
    body: Option<String>,
    headers: Vec<String>,
    format: &OutputFormat,
) -> Result<()> {
    let headers = parse_headers(&headers);

    eprintln!("Benchmarking {url}");
    eprintln!("  {total} requests, {concurrency} concurrent\n");

    let results =
        runner::execute(url, total, concurrency, method, timeout_secs, body, headers).await?;
    output::display(&results, format);

    Ok(())
}

fn parse_headers(raw: &[String]) -> Vec<(String, String)> {
    raw.iter()
        .filter_map(|h| {
            let (key, value) = h.split_once(':')?;
            Some((key.trim().to_string(), value.trim().to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_headers() {
        let raw = vec![
            "Content-Type: application/json".to_string(),
            "Authorization: Bearer token123".to_string(),
        ];
        let headers = parse_headers(&raw);
        assert_eq!(headers.len(), 2);
        assert_eq!(headers[0].0, "Content-Type");
        assert_eq!(headers[0].1, "application/json");
    }

    #[test]
    fn skips_malformed_headers() {
        let raw = vec!["invalid-header".to_string(), "Good: value".to_string()];
        let headers = parse_headers(&raw);
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0].0, "Good");
    }
}
