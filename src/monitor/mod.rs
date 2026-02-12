mod alert;
mod checker;
mod config;

use anyhow::Result;
use crate::cli::OutputFormat;
use crate::output;

pub use config::MonitorConfig;

pub async fn run(config_path: &str, once: bool, format: &OutputFormat) -> Result<()> {
    let cfg = MonitorConfig::load(config_path)?;

    loop {
        let results = checker::check_all(&cfg.endpoints).await;

        if !once {
            print!("\x1B[2J\x1B[1;1H");
        }

        output::display(&results, format);

        let down: Vec<_> = results.checks.iter().filter(|c| !c.is_up).collect();
        if !down.is_empty() {
            alert::send_alerts(&cfg.alerts, &down).await;
        }

        if once {
            break;
        }

        tokio::time::sleep(std::time::Duration::from_secs(cfg.interval)).await;
    }

    Ok(())
}
