# Tasks: LLM Token Usage Desktop Widget

**Input**: Design documents from `/specs/001-token-usage-widget/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/, verification-matrix.md

**Tests**: Included (TDD per constitution).

**Organization**: Tasks grouped by user story.

## Phase 1: Setup (Shared Infrastructure)

- [x] T001 Create project structure per plan (Cargo.toml, src/, tests/)
- [x] T002 Initialize Rust crate with dependencies (winit, egui, reqwest, tokio, serde, toml, directories, tray-icon)
- [x] T003 [P] Configure rustfmt and clippy in .rustfmt.toml / clippy.toml

## Phase 2: Foundational (Blocking Prerequisites)

- [x] T004 Define config structs in src/config.rs (WidgetConfig, ProviderConfig) per data-model.md
- [x] T005 [P] Implement config load/save (TOML) in src/config.rs
- [x] T006 [P] Define UsageSnapshot and Provider trait in src/usage.rs and src/providers/mod.rs
- [x] T007 Implement generic HTTP provider fetch in src/providers/generic.rs (Bearer auth, configurable json_path, 10s timeout)
- [x] T008 [P] Implement OpenAI provider in src/providers/openai.rs per FR-011
- [x] T009 [P] Implement Anthropic provider in src/providers/anthropic.rs per FR-011
- [x] T010 Configure error handling and logging in src/main.rs (no secret logging) per FR-012
- [x] T011 Setup app state and channel plumbing in src/app.rs
- [x] T012 [P] Implement single-instance guard via named mutex in src/main.rs per FR-013
- [x] T013 [P] Unit tests for config parsing in tests/unit/config_test.rs
- [x] T014 [P] Unit tests for usage parsing in tests/unit/usage_test.rs

**Checkpoint**: Foundation ready.

## Phase 3: User Story 1 - View usage (Priority: P1) 🎯 MVP

**Goal**: Display token usage in translucent always-on-top widget.

**Independent Test**: Launch with one provider; usage appears and updates.

- [x] T015 [US1] Implement window creation (transparent, always-on-top) with opaque fallback + warning log in src/main.rs per FR-015
- [x] T016 [US1] Implement egui rendering of usage in src/ui/mod.rs
- [x] T017 [US1] Wire refresh loop with retry/backoff (3 retries, 2s/4s/8s, stale flag) in src/app.rs per FR-016
- [x] T018 [US1] Implement drag-to-move window in src/main.rs
- [x] T019 [US1] Persist window position in src/config.rs / state.toml
- [x] T020 [US1] Implement system-tray quit menu + Alt+F4 persisting position in src/main.rs per FR-014
- [x] T021 [P] [US1] Unit test backoff/retry logic in tests/unit/backoff_test.rs
- [x] T022 [P] [US1] Unit test position clamp logic in tests/unit/position_test.rs
- [x] T023 [US1] Integration test: launch with one provider, usage visible within 10s

**Checkpoint**: US1 functional.

## Phase 4: User Story 2 - Configure providers (Priority: P2)

**Goal**: Multi-provider support with error states.

**Independent Test**: Two providers configured; both shown; invalid key shows error.

- [x] T024 [P] [US2] Add provider list handling in src/config.rs
- [x] T025 [US2] Render multiple provider panels in src/ui/mod.rs
- [x] T026 [US2] Handle fetch errors per provider (error badge, others unaffected) in src/app.rs per SC-005
- [x] T027 [US2] Backoff/retry on rate limit (429 → Retry-After/60s, "rate limited" badge) in src/providers/generic.rs per SC-010
- [x] T028 [P] [US2] Integration test: two providers shown; invalid key shows error state

**Checkpoint**: US2 functional.

## Phase 5: User Story 3 - Persist settings (Priority: P3)

**Goal**: Remember position/settings across restarts.

**Independent Test**: Move, close, reopen restores position.

- [x] T029 [US3] Load saved position on startup with monitor clamp in src/main.rs per SC-006/SC-011
- [x] T030 [US3] Save position on move/close in src/main.rs
- [x] T031 [US3] Load/save opacity setting (0.3–1.0, 0.05 steps, clamp invalid) in src/config.rs per SC-007
- [x] T032 [US3] Integration test: move, close, reopen restores position

**Checkpoint**: US3 functional.

## Phase N: Polish & Cross-Cutting Concerns

- [x] T033 [P] Documentation in README.md (config + permissions guidance) per FR-012
- [x] T034 [P] Additional unit tests in tests/unit/ (config, usage, backoff, position)
- [x] T035 Run quickstart validation
- [x] T036 Security: verify no secrets logged; file permissions guidance
- [x] T037 Soak test: 24h memory/CPU bounds per SC-012
- [x] T038 [P] Performance measurement task: verify <50MB RAM and <2% CPU idle per SC-002
- [x] T039 [P] Soak harness: 95% refresh success under normal network per SC-003

## Dependencies & Execution Order

- Setup -> Foundational -> User Stories -> Polish
- US1 is MVP; US2/US3 can follow.
- Foundational includes provider implementations and single-instance guard (blocks all stories).

## Implementation Strategy

MVP first: US1 only, then US2, US3.