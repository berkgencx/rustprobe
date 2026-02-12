use reqwest::Client;
use serde_json::json;

use super::checker::CheckResult;
use super::config::AlertConfig;

pub async fn send_alerts(config: &AlertConfig, down: &[&CheckResult]) {
    let message = format_message(down);

    if let Some(discord) = &config.discord {
        send_discord(&discord.webhook_url, &message).await;
    }

    if let Some(telegram) = &config.telegram {
        send_telegram(&telegram.bot_token, &telegram.chat_id, &message).await;
    }
}

fn format_message(down: &[&CheckResult]) -> String {
    let mut msg = String::from("Endpoints down:\n");
    for check in down {
        let err = check.error.as_deref().unwrap_or("unknown");
        msg.push_str(&format!("  - {} ({})\n", check.name, err));
    }
    msg
}

async fn send_discord(webhook_url: &str, message: &str) {
    let client = Client::new();
    let _ = client
        .post(webhook_url)
        .json(&json!({ "content": message }))
        .send()
        .await;
}

async fn send_telegram(bot_token: &str, chat_id: &str, message: &str) {
    let url = format!("https://api.telegram.org/bot{bot_token}/sendMessage");
    let client = Client::new();
    let _ = client
        .post(&url)
        .json(&json!({
            "chat_id": chat_id,
            "text": message,
        }))
        .send()
        .await;
}
