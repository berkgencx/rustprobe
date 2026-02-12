mod ports;
mod scanner;

use anyhow::{bail, Result};
use crate::cli::OutputFormat;
use crate::output;


pub fn parse_ports(input: &str) -> Result<Vec<u16>> {
    let mut result = Vec::new();

    for segment in input.split(',') {
        let segment = segment.trim();
        if let Some((start, end)) = segment.split_once('-') {
            let start: u16 = start.trim().parse()?;
            let end: u16 = end.trim().parse()?;
            if start > end {
                bail!("invalid port range: {start}-{end}");
            }
            result.extend(start..=end);
        } else {
            result.push(segment.parse()?);
        }
    }

    Ok(result)
}

pub async fn run(
    target: &str,
    port_input: &str,
    concurrency: usize,
    timeout_ms: u64,
    format: &OutputFormat,
) -> Result<()> {
    let ports = parse_ports(port_input)?;
    let total = ports.len();

    eprintln!("Scanning {target} ({total} ports)...\n");

    let results = scanner::scan(target, ports, concurrency, timeout_ms).await?;
    output::display(&results, format);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_single_port() {
        let ports = parse_ports("80").unwrap();
        assert_eq!(ports, vec![80]);
    }

    #[test]
    fn parse_port_range() {
        let ports = parse_ports("20-25").unwrap();
        assert_eq!(ports, vec![20, 21, 22, 23, 24, 25]);
    }

    #[test]
    fn parse_mixed_input() {
        let ports = parse_ports("22,80,443,8080-8082").unwrap();
        assert_eq!(ports, vec![22, 80, 443, 8080, 8081, 8082]);
    }

    #[test]
    fn reject_inverted_range() {
        assert!(parse_ports("100-50").is_err());
    }

    #[test]
    fn reject_non_numeric() {
        assert!(parse_ports("abc").is_err());
    }
}
