# rustprobe

Network toolkit for monitoring, scanning, and benchmarking. Single binary, three commands.

## Install

```bash
cargo install --path .
```

## Usage

### Port Scanning

```bash
rustprobe scan example.com
rustprobe scan 192.168.1.1 -p 22,80,443,3000-9000
rustprobe scan example.com -p 1-65535 -c 500 -t 2000
```

### HTTP Benchmarking

```bash
rustprobe bench https://api.example.com/health
rustprobe bench https://api.example.com/data -n 1000 -c 50
rustprobe bench https://api.example.com/users -m POST -b '{"name":"test"}' -H "Content-Type: application/json"
```

### Endpoint Monitoring

```bash
rustprobe monitor -c config.toml
rustprobe monitor -c config.toml --once
```

Example `config.toml`:

```toml
interval = 30

[[endpoints]]
name = "Web"
url = "https://example.com"
expected_status = 200

[[endpoints]]
name = "Database"
host = "localhost"
port = 5432
endpoint_type = "tcp"

[alerts.discord]
webhook_url = "https://discord.com/api/webhooks/..."

[alerts.telegram]
bot_token = "..."
chat_id = "..."
```

### JSON Output

All commands support `--output json` for scripting and piping:

```bash
rustprobe scan example.com --output json
rustprobe bench https://example.com -n 50 --output json
rustprobe monitor -c config.toml --once --output json
```

## License

MIT
