# token-plan-budget-weight Constitution
<!-- Project Constitution -->

## Core Principles

### I. Rust-First
All application code MUST be written in Rust. Unsafe code is permitted only where required for platform interop and MUST be isolated and documented. Memory safety and predictable performance are non-negotiable.

### II. Windows-First MVP
The MVP targets Windows desktop. Platform-specific code MUST be gated behind cfg/target abstractions so macOS/Linux support can be added later without rewrites. Cross-platform expansion is a follow-up, not a blocker for MVP.

### III. Test-First (NON-NEGOTIABLE)
Tests MUST be written before implementation for non-trivial logic. Red-Green-Refactor cycle is mandatory. Unit tests for parsing/calculation; integration tests for window/widget behavior where feasible.

### IV. Lightweight & Non-Intrusive
The widget MUST be translucent, always-on-top, and low resource usage (minimal CPU/memory). It MUST not block user workflow. Polling intervals for usage data MUST be configurable and conservative.

### V. Simplicity & YAGNI
Start with the minimum viable feature set: display token plan usage for supported providers. Avoid premature abstraction. Three similar lines of code is better than a premature abstraction.

## Technology Stack
- Language: Rust (stable toolchain)
- Windowing: platform windowing crate (e.g., winit) with Windows-specific extensions
- Rendering: lightweight (egui or raw GDI for MVP)
- HTTP: reqwest (blocking or async) for provider APIs
- Serialization: serde + serde_json
- Configuration: TOML (config file in user app data)

## Development Workflow
- `cargo fmt` and `cargo clippy` MUST pass before commit.
- `cargo test` MUST pass.
- Conventional commits.
- PRs require review.

## Governance
Constitution supersedes all other practices. Amendments require documentation and version bump. All PRs must verify compliance. Complexity must be justified.

**Version**: 1.0.0 | **Ratified**: 2026-12-27 | **Last Amended**: 2026-12-27
