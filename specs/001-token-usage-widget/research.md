# Research

## Decisions

### Windowing/rendering
- Decision: Use winit for window creation with transparent + always-on-top attributes; egui for rendering via egui-wgpu.
- Rationale: Cross-platform capable later; egui simplifies UI; transparent windows supported on Windows.
- Alternatives: raw Win32 GDI (more work, Windows-only), tauri (heavier).

### HTTP
- Decision: reqwest with tokio runtime for async fetches; run fetch in background task, send results via channel.
- Rationale: Non-blocking UI; standard ecosystem.
- Alternatives: ureq (sync, simpler but blocks).

### Config format
- Decision: TOML in %APPDATA%/token-plan-budget-weight/config.toml.
- Rationale: Human-editable, Rust-friendly (toml crate).
- Alternatives: JSON.

### Provider abstraction
- Decision: Trait `Provider` with `fetch_usage(&self) -> Result<UsageSnapshot>`; generic REST provider configured by endpoint + JSON path.
- Rationale: Extensible to multiple LLM providers without code changes.

### Single instance
- Decision: Use a named mutex on Windows to prevent duplicate instances.
- Rationale: Avoid overlapping widgets.

## NEEDS CLARIFICATION resolved
- None remaining; reasonable defaults chosen.
