# Data Model

## ProviderConfig
- name: string
- kind: enum (openai, anthropic, generic)
- endpoint: url (usage endpoint)
- api_key: string (secret)
- extra: map (headers, json paths)

## UsageSnapshot
- provider: string
- tokens_used: u64
- tokens_limit: u64 (optional)
- plan_name: string (optional)
- fetched_at: timestamp
- error: string (optional)

## WidgetConfig
- providers: list<ProviderConfig>
- refresh_interval_secs: u64 (default 300)
- opacity: f32 (default 0.85)
- position: {x, y} (optional)
- always_on_top: bool (default true)

## State transitions
- Idle -> Fetching -> Updated | Error
- On error, keep last snapshot with stale flag.
