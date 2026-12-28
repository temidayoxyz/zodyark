# Changelog

All notable changes to Zodyark are documented here.

## [2.0.0] — Unreleased

- Added collapsible navigation, time-aware Home, interactive interval averages and diagnostic confidence.
- Added optional streamed AI responses and on-demand Linux TCP process sampling.
- Added desktop view search, light and dark color systems and a connected Z icon.
- Added local adapter rates, range-wide timeline sampling and evidence previews for reports.
- Fixed monitoring pause state, disabled-interval accounting and forecast retention.
- Added provider presets, catalog and local model discovery, inference testing and cancellation.
- Protected existing report files and pinned AI requests to reviewed evidence.

See [Zodyark 2.0 release notes](docs/releases/v2.0.0.md).

## [1.1.0] - 2026-08-21

### Added

- Data usage tracking: per-adapter byte counters sampled while the app runs, accumulated into hourly buckets, with daily, weekly, monthly, and yearly views and an accessible data table.
- Optional monthly data cap (GiB) with a progress indicator; household basis is preferred when router totals are available.
- Experimental, credential-free UPnP IGD adapter that reads a router's WAN byte counters so whole-network usage (phones and other devices combined) appears alongside this computer's usage. Off by default.
- Per-device traffic capability (`PerDeviceTraffic`) and data model, ready for hardware-verified vendor adapters; capture checklist for carrier CPEs such as the Airtel ODU under `fixtures/routers/airtel-odu/`.
- Usage history retention independent of snapshot retention (default 400 days) so yearly views keep a full year; “Clear local history” now also deletes measured usage.

### Changed

- Retention enforcement now actually runs (startup and daily); previously the pruning routine existed but was never invoked.

## [1.0.0] - 2026-08-03

### Added

- Native Tauri 2 desktop application with main and compact windows, tray lifecycle, autostart, single-instance handling, and sustained native notifications.
- Cancellable DNS, TCP, and small HTTPS quorum monitoring with deterministic connection scoring and activity suitability.
- Evidence-first diagnoses and local half-hour Internet Weather forecasts with explicit readiness and uncertainty states.
- SQLite history, migrations, retention controls, deletion, and CSV/JSON/self-contained HTML reports.
- Optional AI explanations through OpenAI, Anthropic, Gemini, Ollama, LM Studio, and validated custom endpoints with OS-native credential storage.
- Capability-gated router framework that makes no unverified hardware claims.
- Five-step privacy-focused onboarding, locally bundled Inter variable font, responsive timeline, reports, settings, and accessibility states.
- Cross-platform CI and native release workflows, licensing, security policy, privacy model, and contributor documentation.

### Known limitations

- The initial community Windows artifacts are not Authenticode-signed.
- Throughput remains unavailable until a documented, consented provider is configured.
- No named router hardware adapter is advertised without real sanitized fixtures.
- AI streaming/cancel controls and custom secret-header entry are not exposed in 1.0.
