# Zodyark implementation plan

Zodyark is a local-first Tauri 2 desktop utility for people who need a plain-language answer to “what is my internet doing?” The application must stay useful without a router adapter, AI provider, account, or hosted service.

## Delivery sequence

1. Establish a reproducible Cargo/pnpm workspace, release workflows, privacy defaults, and the original “quiet observatory” visual system.
2. Implement pure Rust domain models, deterministic health/activity scoring, diagnoses, Internet Weather, and typed errors.
3. Implement cancellable real network probes, local SQLite persistence, retention, sanitized reporting, router capability boundaries, and opt-in AI provider boundaries.
4. Coordinate those services from a small Tauri command surface with one monitoring supervisor, tray behavior, two windows, single-instance handling, native notifications, autostart, and window-state restoration.
5. Build the five-step onboarding and complete desktop/compact experiences, including all empty, unsupported, learning, paused, offline, and error states.
6. Verify formatting, linting, unit/property/storage/UI tests, the production web build, Rust workspace, and native Windows package.

## Product design direction

Subject: a quiet desktop observatory for home workers, gamers, and ordinary users who need actionable connection evidence. The Overview has one job: make the current condition, cause, and next safe action legible in two seconds.

### Tokens

- `Observatory canvas` `#F4F5F0` / night `#0F1110`
- `Instrument surface` `#FFFFFF` / night `#161917`
- `Graphite` `#171917`; `secondary graphite` `#686D68`
- `Orbit lime` `#C7F24B` for focus, primary action, and current observations only
- State colors: excellent `#39C984`, good `#71C96B`, fair `#E0AE42`, poor `#EC7458`, critical `#E24D4D`
- Type: locally bundled Inter Variable for UI; `ui-monospace` only for terse technical identifiers and timestamps; metrics use tabular numerals.

### Layout study

```text
┌────────────┬──────────────────────────────────────────────┐
│ Zodyark    │ network / state                  run test   │
│ overview ● │                                              │
│ weather    │  CONDITION       evidence ribbon            │
│ timeline   │  78  Good        ──●──────●────────●──       │
│ diagnosis  │  plain-language cause                       │
│ router     │                                              │
│ reports    │  metrics            activity fit            │
│ assistant  │  current diagnosis Internet Weather         │
│ settings   │                                              │
└────────────┴──────────────────────────────────────────────┘
```

The signature element is the observation ribbon: a restrained horizontal trace whose three nodes encode current evidence, recent stability, and likely next change. It comes directly from the brand’s incomplete orbital ring and gives the application identity without decorative space imagery. The surrounding UI stays flat and disciplined so the ribbon remains the single visual risk.

## Quality gates

- No normal automated test uses the public internet.
- No frontend code owns monitoring, diagnosis, forecast, or persistence logic.
- Missing measurements remain absent, never zero-filled.
- All network and provider calls have timeouts and cancellation.
- Secrets, cookies, authorization, and sensitive query parameters are redacted before logs or export.
- Production builds contain no simulator controls or fabricated measurements.
- Hardware adapters are labeled experimental until verified against real sanitized fixtures.
