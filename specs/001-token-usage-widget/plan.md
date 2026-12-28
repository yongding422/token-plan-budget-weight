# Implementation Plan: LLM Token Usage Desktop Widget

**Branch**: `001-token-usage-widget` | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

## Summary

Build a translucent, always-on-top desktop widget in Rust that displays token/plan usage for multiple LLM providers on Windows (MVP), with configurable refresh, drag-to-move, and persisted position/settings.

## Technical Context

**Language/Version**: Rust stable (1.75+)
**Primary Dependencies**: winit (windowing), egui + egui-winit + egui-wgpu (rendering), reqwest + tokio (HTTP), serde/serde_json/toml (serialization), directories (paths), tray-icon (system tray)
**Storage**: TOML config file in %APPDATA%/token-plan-budget-weight/config.toml; state.toml for position
**Testing**: cargo test (unit + integration)
**Target Platform**: Windows 10/11 (MVP); cross-platform later
**Project Type**: desktop-app
**Performance Goals**: <2% CPU idle, <50MB RAM, usage visible within 10s
**Constraints**: translucent, always-on-top, low resource, single instance, fallback to opaque if transparency unavailable
**Scale/Scope**: single user, single instance, OpenAI + Anthropic providers in MVP

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- I. Rust-First: PASS (Rust)
- II. Windows-First MVP: PASS (Windows target, cfg-gated)
- III. Test-First: PASS (cargo test)
- IV. Lightweight & Non-Intrusive: PASS (targets)
- V. Simplicity & YAGNI: PASS (MVP scope)

## Project Structure

### Documentation (this feature)

```text
specs/001-token-usage-widget/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── verification-matrix.md
├── contracts/
└── tasks.md
```

### Source Code (repository root)

```text
Cargo.toml
src/
├── main.rs
├── app.rs
├── config.rs
├── usage.rs
├── providers/
│   ├── mod.rs
│   ├── generic.rs
│   ├── openai.rs
│   └── anthropic.rs
└── ui/
    └── mod.rs
tests/
├── unit/
└── integration/
```

**Structure Decision**: Single Rust crate with modules for config, providers, usage, ui. Tests under tests/.

## Verification Matrix

See [verification-matrix.md](./verification-matrix.md) for the mapping of functional requirements and success criteria to verification methods and live gates.

## Complexity Tracking

No violations.
