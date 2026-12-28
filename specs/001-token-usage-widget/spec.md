# Feature Specification: LLM Token Usage Desktop Widget

**Feature Branch**: `001-token-usage-widget`

**Created**: 2026-12-27

**Status**: Draft

**Input**: User description: "This is a project to create a window widget to show the token plan usage for different LLM provider, it should be a translucent widget that stick on the windows desktop (start with windows in MVP first, later expend to other OS), I want to use Rust."

## Clarifications

### Session 2026-12-28

- Q: Which LLM providers and API contracts are in MVP scope? → A: OpenAI and Anthropic only; each provider uses its documented usage endpoint with Bearer-token auth and a JSON response mapped via configurable json_path; generic provider remains for custom endpoints.
- Q: How are API keys stored and protected? → A: Plain TOML in %APPDATA%/token-plan-budget-weight/config.toml with file ACL guidance (user-only read) and no encryption in MVP; keys never logged.
- Q: What happens when a second instance launches? → A: Detect via named mutex and exit silently with code 0; no second window.
- Q: How does the user quit the widget? → A: System-tray icon with "Quit" menu item plus Alt+F4; no global hotkey in MVP.
- Q: What if transparency/always-on-top is unavailable? → A: Fall back to opaque window and log warning; widget still runs.
- Q: What are refresh retry/backoff limits? → A: 3 retries with exponential backoff (2s,4s,8s), 10s HTTP timeout, stale flag after first failure, no crash.
- Q: What is the acceptance criterion for error-state display? → A: Provider panel shows red error badge with short message within one refresh cycle; other providers unaffected.
- Q: What is the acceptance criterion for drag persistence across monitors? → A: Saved {x,y} clamped to a visible monitor on restore; off-screen coords reset to primary monitor top-left + 100px.
- Q: What is the acceptance criterion for opacity? → A: Configurable 0.3–1.0 in 0.05 steps; invalid values clamped; default 0.85.
- Q: What is the acceptance criterion for quit? → A: Tray "Quit" exits within 2s and persists position; process terminates with code 0.
- Q: What is the acceptance criterion for stale indicator? → A: After one failed refresh, panel shows "stale" badge with last-fetched timestamp; clears on next success.
- Q: What is the acceptance criterion for rate-limit backoff? → A: On HTTP 429, wait Retry-After or 60s, then retry; panel shows "rate limited" badge.
- Q: What is the acceptance criterion for multi-monitor clamp? → A: Widget rectangle fully inside union of monitor work areas; if not, clamp to nearest monitor.
- Q: What is the acceptance criterion for 24h continuous run? → A: Memory growth < 10 MB over 24h; no unhandled panics; CPU idle < 2%.

## User Scenarios & Testing

### User Story 1 - View current token usage at a glance (Priority: P1)

As a developer using multiple LLM providers, I want a small translucent widget on my desktop that shows my current token/plan usage, so I can monitor consumption without opening a browser.

**Why this priority**: Core value of the product; without visible usage data the widget is useless.

**Independent Test**: Launch the widget configured with one provider; verify usage numbers appear and update.

**Acceptance Scenarios**:

1. **Given** the widget is running and configured with a provider API key, **When** it starts, **Then** it displays current token usage and plan limits within 10 seconds.
2. **Given** usage data is displayed, **When** the refresh interval elapses, **Then** the displayed values update to reflect latest usage.
3. **Given** the widget is running, **When** the user drags it, **Then** it moves and stays in the new position.

---

### User Story 2 - Configure providers (Priority: P2)

As a user, I want to add/remove/configure LLM providers (API keys, endpoints) so I can track usage across providers.

**Why this priority**: Multi-provider support is a stated goal; needed for real-world use.

**Independent Test**: Add a second provider in config; restart widget; verify both providers' usage shown.

**Acceptance Scenarios**:

1. **Given** a config file lists two providers, **When** widget starts, **Then** usage for both is displayed.
2. **Given** an invalid API key, **When** usage fetch fails, **Then** widget shows an error state for that provider without crashing.

---

### User Story 3 - Persist position and settings (Priority: P3)

As a user, I want the widget to remember its position and settings between restarts.

**Why this priority**: Quality-of-life; improves daily use.

**Independent Test**: Move widget, close, reopen; verify position restored.

**Acceptance Scenarios**:

1. **Given** widget was moved, **When** reopened, **Then** it appears at the saved position.

---

### Edge Cases

- What happens when network is unavailable? Widget shows last known values with stale indicator.
- How does system handle rate limits? Back off and retry with exponential delay.
- What happens when provider API changes? Show error; do not crash.
- What happens on multiple monitors? Widget clamps to visible area.
- What happens when a second instance starts? Exit silently; no second window.
- What happens when transparency unavailable? Fall back to opaque window and log warning.
- What happens on HTTP 429? Wait Retry-After or 60s, show "rate limited" badge.

## Requirements

### Functional Requirements

- **FR-001**: System MUST display token usage and plan limits for at least one LLM provider.
- **FR-002**: System MUST support configuring multiple providers via a config file.
- **FR-003**: System MUST refresh usage data on a configurable interval.
- **FR-004**: System MUST render as a translucent, always-on-top window.
- **FR-005**: System MUST allow the user to drag/move the widget.
- **FR-006**: System MUST persist window position and settings across restarts.
- **FR-007**: System MUST handle fetch errors gracefully (show error state, no crash).
- **FR-008**: System MUST start on Windows desktop (MVP).
- **FR-009**: System MUST store secrets (API keys) in a user config file with documented permissions guidance (see FR-012 for storage details).
- **FR-010**: System MUST expose a way to quit the widget.
- **FR-011**: System MUST support OpenAI and Anthropic providers via documented usage endpoints with Bearer-token auth and configurable JSON response mapping.
- **FR-012**: System MUST store API keys in %APPDATA%/token-plan-budget-weight/config.toml with user-only file permissions guidance and never log secrets.
- **FR-013**: System MUST enforce single instance via a named mutex and exit silently if already running.
- **FR-014**: System MUST provide quit via system-tray menu and Alt+F4, persisting position on exit.
- **FR-015**: System MUST fall back to an opaque window with a logged warning when transparency or always-on-top is unavailable.
- **FR-016**: System MUST retry failed fetches up to 3 times with exponential backoff (2s/4s/8s), 10s HTTP timeout, and mark data stale after first failure without crashing.

### Key Entities

- **Provider**: name, type, endpoint, credentials, usage endpoint
- **UsageSnapshot**: provider, tokens used, tokens limit, plan name, fetched at
- **WidgetConfig**: providers list, refresh interval, window position, opacity

## Success Criteria

### Measurable Outcomes

- **SC-001**: Users see usage data within 10 seconds of launch.
- **SC-002**: Widget uses less than 50 MB RAM and under 2% CPU at idle.
- **SC-003**: 95% of refreshes complete without errors under normal network.
- **SC-004**: Widget remains visible and usable after 24 hours continuous run.
- **SC-005**: On fetch failure, provider panel shows error badge with short message within one refresh cycle; other providers unaffected.
- **SC-006**: Restored position is clamped to a visible monitor; off-screen coords reset to primary monitor top-left + 100px.
- **SC-007**: Opacity configurable from 0.3 to 1.0 in 0.05 steps; invalid values clamped; default 0.85.
- **SC-008**: Tray "Quit" exits within 2 seconds, persists position, and terminates process with code 0.
- **SC-009**: After a failed refresh, panel shows "stale" badge with last-fetched timestamp; clears on next success.
- **SC-010**: On HTTP 429, widget waits Retry-After or 60s then retries and shows "rate limited" badge.
- **SC-011**: Widget rectangle stays fully within union of monitor work areas; otherwise clamped to nearest monitor.
- **SC-012**: Over 24 hours, memory growth < 10 MB, no unhandled panics, idle CPU < 2%.

## Assumptions

- Target OS for MVP is Windows 10/11.
- Users provide their own API keys; no OAuth flows in MVP.
- Network access available for usage queries.
- A single instance of the widget runs at a time.
- Cross-platform (macOS/Linux) deferred to post-MVP.
