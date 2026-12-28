# Verification Matrix: LLM Token Usage Desktop Widget

**Feature**: 001-token-usage-widget | **Date**: 2026-12-28

## Live Gates (preserved)

- G1: Constitution Check must pass before Phase 0 research (plan.md).
- G2: Constitution Check re-check after Phase 1 design (plan.md).
- G3: Review spec gate (workflow.yml) — approve/reject before planning.
- G4: Review plan gate (workflow.yml) — approve/reject before task generation.
- G5: cargo fmt and cargo clippy must pass before commit (constitution).
- G6: cargo test must pass (constitution).

## Requirement → Verification Mapping

| ID | Requirement | Verification Method | Gate |
|----|-------------|---------------------|------|
| FR-001 | Display token usage and plan limits | Unit test usage parsing + integration smoke | G6 |
| FR-002 | Configure multiple providers via config file | Unit test config parsing | G6 |
| FR-003 | Refresh on configurable interval | Integration test timer | G6 |
| FR-004 | Translucent, always-on-top window | Manual + integration window attrs | G6 |
| FR-005 | Drag/move widget | Manual + integration | G6 |
| FR-006 | Persist position and settings | Integration restart test | G6 |
| FR-007 | Graceful fetch errors | Unit test provider fetch mock | G6 |
| FR-008 | Start on Windows desktop | Build + manual smoke | G5 |
| FR-009 | Store secrets with permissions guidance | Config contract review | G1 |
| FR-010 | Expose quit | Manual + integration | G6 |
| FR-011 | OpenAI + Anthropic providers | Provider contract tests | G6 |
| FR-012 | API keys in config.toml, user-only perms, never logged | Security review + grep | G5 |
| FR-013 | Single instance via named mutex | Integration second-launch test | G6 |
| FR-014 | Quit via tray + Alt+F4, persist position | Manual + integration | G6 |
| FR-015 | Fallback to opaque window + log | Integration env test | G6 |
| FR-016 | Retry 3x exponential backoff, 10s timeout, stale flag | Unit test backoff logic | G6 |

## Success Criteria → Verification Mapping

| ID | Success Criterion | Verification Method | Gate |
|----|-------------------|---------------------|------|
| SC-001 | Usage visible within 10s | Integration timing | G6 |
| SC-002 | <50MB RAM, <2% CPU idle | Manual perf measurement | G4 |
| SC-003 | 95% refreshes succeed | Integration soak | G6 |
| SC-004 | Usable after 24h | Soak test | G6 |
| SC-005 | Error badge within one refresh cycle | Integration mock | G6 |
| SC-006 | Restored position clamped | Unit test clamp logic | G6 |
| SC-007 | Opacity 0.3–1.0 in 0.05 steps | Unit test validation | G6 |
| SC-008 | Quit within 2s, code 0 | Integration test | G6 |
| SC-009 | Stale badge + timestamp | Integration mock | G6 |
| SC-010 | 429 wait Retry-After/60s + badge | Unit test backoff | G6 |
| SC-011 | Rectangle within monitor work areas | Unit test clamp | G6 |
| SC-012 | 24h memory <10MB, no panics, CPU<2% | Soak test | G6 |

## Blocking Gaps Resolved (6)

1. Provider API contracts (FR-011)
2. Secret storage (FR-012)
3. Single instance (FR-013)
4. Quit mechanism (FR-014)
5. Transparency fallback (FR-015)
6. Refresh retry/backoff (FR-016)

## Acceptance Gaps Resolved (8)

1. Error-state display (SC-005)
2. Drag persistence across monitors (SC-006)
3. Opacity range (SC-007)
4. Quit acceptance (SC-008)
5. Stale indicator (SC-009)
6. Rate-limit backoff (SC-010)
7. Multi-monitor clamp (SC-011)
8. 24h continuous run (SC-012)

## Notes

- No application code modified.
- All live gates preserved.
