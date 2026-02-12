use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "rustprobe",
    version,
    about = "Network toolkit for monitoring, scanning, and benchmarking"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    /// Output format (text or json)
    #[arg(long, default_value = "text", global = true)]
    pub output: OutputFormat,
}

#[derive(Clone, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Subcommand)]
pub enum Command {
    /// Monitor endpoint health and send alerts on failure
    Monitor {
        /// Path to TOML config file
        #[arg(short, long)]
        config: String,

        /// Run a single check instead of continuous monitoring
        #[arg(long)]
        once: bool,
    },
    /// Scan open ports on a target host
    Scan {
        /// Target host or IP address
        target: String,

        /// Port range: "1-1024", "80,443,8080", or "20-25,80,443"
        #[arg(short, long, default_value = "1-1024")]
        ports: String,

        /// Maximum concurrent connections
        #[arg(short, long, default_value_t = 200)]
        concurrency: usize,

        /// Connection timeout in milliseconds
        #[arg(short, long, default_value_t = 1000)]
        timeout: u64,
    },
    /// Benchmark an HTTP endpoint
    Bench {
        /// Target URL to benchmark
        url: String,

        /// Total number of requests to send
        #[arg(short = 'n', long, default_value_t = 100)]
        requests: usize,

        /// Number of concurrent workers
        #[arg(short, long, default_value_t = 10)]
        concurrency: usize,

        /// HTTP method
        #[arg(short, long, default_value = "GET")]
        method: String,

        /// Request timeout in seconds
        #[arg(short, long, default_value_t = 30)]
        timeout: u64,

        /// Request body for POST/PUT
        #[arg(short, long)]
        body: Option<String>,

        /// Custom headers in "Key: Value" format
        #[arg(short = 'H', long)]
        header: Vec<String>,
    },
}
