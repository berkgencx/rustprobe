use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
pub struct MonitorConfig {
    #[serde(default = "default_interval")]
    pub interval: u64,
    pub endpoints: Vec<Endpoint>,
    #[serde(default)]
    pub alerts: AlertConfig,
}

fn default_interval() -> u64 {
    30
}

#[derive(Deserialize, Clone)]
pub struct Endpoint {
    pub name: String,
    pub url: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    #[serde(default)]
    pub endpoint_type: EndpointType,
    #[serde(default = "default_expected_status")]
    pub expected_status: u16,
    #[serde(default = "default_timeout")]
    pub timeout: u64,
}

fn default_expected_status() -> u16 {
    200
}

fn default_timeout() -> u64 {
    5
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "lowercase")]
pub enum EndpointType {
    #[default]
    Http,
    Tcp,
}

#[derive(Deserialize, Default)]
pub struct AlertConfig {
    pub discord: Option<DiscordConfig>,
    pub telegram: Option<TelegramConfig>,
}

#[derive(Deserialize)]
pub struct DiscordConfig {
    pub webhook_url: String,
}

#[derive(Deserialize)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub chat_id: String,
}

impl MonitorConfig {
    pub fn load(path: &str) -> Result<Self> {
        let content =
            fs::read_to_string(path).with_context(|| format!("cannot read config: {path}"))?;
        toml::from_str(&content).with_context(|| "invalid config format")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minimal_config() {
        let raw = r#"
            [[endpoints]]
            name = "test"
            url = "http://localhost"
        "#;
        let cfg: MonitorConfig = toml::from_str(raw).unwrap();
        assert_eq!(cfg.endpoints.len(), 1);
        assert_eq!(cfg.interval, 30);
    }

    #[test]
    fn parse_tcp_endpoint() {
        let raw = r#"
            [[endpoints]]
            name = "db"
            host = "localhost"
            port = 5432
            endpoint_type = "tcp"
        "#;
        let cfg: MonitorConfig = toml::from_str(raw).unwrap();
        assert!(matches!(cfg.endpoints[0].endpoint_type, EndpointType::Tcp));
    }

    #[test]
    fn parse_full_config() {
        let raw = r#"
            interval = 10

            [[endpoints]]
            name = "api"
            url = "https://api.example.com"
            expected_status = 200
            timeout = 3

            [alerts.discord]
            webhook_url = "https://discord.com/api/webhooks/test"

            [alerts.telegram]
            bot_token = "token123"
            chat_id = "12345"
        "#;
        let cfg: MonitorConfig = toml::from_str(raw).unwrap();
        assert_eq!(cfg.interval, 10);
        assert!(cfg.alerts.discord.is_some());
        assert!(cfg.alerts.telegram.is_some());
    }
}
