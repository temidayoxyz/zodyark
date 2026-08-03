# Implementation status

Verified on 2026-08-03. “Complete” means implemented and covered by the listed source/build checks; it never means a capability interface alone.

## Complete for 1.0

- Tauri 2 desktop runtime, React UI, five-step onboarding, compact window, tray lifecycle, single instance, autostart, and window-state restoration.
- One cancellable Rust monitoring supervisor with Data Saver, Balanced, and Detailed cadences.
- Unprivileged local-route detection plus DNS and multi-provider TCP/HTTPS quorum probes with timeouts, byte accounting, and no shell-command dependency.
- Deterministic weighted scoring, smoothing, activity fit, evidence-first diagnoses, and local half-hour Internet Weather forecasts with learning/readiness states.
- SQLite migrations, WAL, foreign keys, typed repositories, configurable retention, clear-history flow, and CSV/JSON/self-contained HTML reports.
- Sustained outage/recovery, prolonged-poor-quality, and confidence-gated forecast notifications.
- OS-native AI secret storage, opt-in payload preview, endpoint policy, size/time limits, cancellation, response normalization, and supported provider adapters.
- Restrictive CSP/capability manifest, redaction helpers, dual licensing, privacy/security/release documentation, and cross-platform CI/release workflows.
- Rust unit/property/storage tests and frontend component/flow tests. Routine automated tests do not use the public internet.

## Deliberate 1.0 limitations

- Throughput is reported as unavailable until a documented, consented provider is configured. The safe connection test measures DNS, latency, jitter, and failed-request rate; it does not silently perform a bulk transfer.
- Router enhancement is capability-gated and optional. No named hardware adapter is advertised because real sanitized hardware fixtures have not yet been supplied and verified.
- ICMP is not used by core monitoring, so normal operation needs no administrator/root privilege.
- AI streaming/cancel UI and custom secret-header entry are not exposed in 1.0; provider requests are bounded and opt-in, and can be abandoned when the app shuts down.

## Platform and release-owner work

- Native bundles must be produced and smoke-tested on their target OS. This workstation verifies Windows; the GitHub workflow produces macOS and Linux drafts on their native runners.
- Windows/macOS code signing and Apple notarization require external certificates and account credentials. Unsigned local artifacts are suitable for QA, not public trust prompts.
- Tray and notification appearance/permission prompts are controlled by each desktop environment.

## Hardware verification required

- Any future named router adapter, radio metric mapping, firmware compatibility claim, or router write action.
