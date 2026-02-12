mod bench;
mod cli;
mod monitor;
mod output;
mod scan;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Command};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Monitor { config, once } => {
            monitor::run(&config, once, &cli.output).await
        }
        Command::Scan {
            target,
            ports,
            concurrency,
            timeout,
        } => scan::run(&target, &ports, concurrency, timeout, &cli.output).await,
        Command::Bench {
            url,
            requests,
            concurrency,
            method,
            timeout,
            body,
            header,
        } => {
            bench::run(
                &url,
                requests,
                concurrency,
                &method,
                timeout,
                body,
                header,
                &cli.output,
            )
            .await
        }
    }
}
