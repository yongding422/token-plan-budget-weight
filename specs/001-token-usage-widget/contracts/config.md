# Config Contract (TOML)

```toml
refresh_interval_secs = 300
opacity = 0.85
always_on_top = true

[[providers]]
name = "OpenAI"
kind = "openai"
endpoint = "https://api.openai.com/v1/usage"
api_key = "sk-..."
```

Position persisted separately in state file: `%APPDATA%/token-plan-budget-weight/state.toml`:
```toml
x = 100
y = 100
```
