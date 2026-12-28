# Privacy and data flow

Zodyark is local-first: no account, telemetry, analytics SDK, hosted backend, or automatic AI request exists.

## Stored locally

- Timestamped connection snapshots, diagnoses, forecasts, sessions, and user settings in SQLite.
- Hourly data-usage byte totals per measurement source (this computer's network adapters, and optionally the router's wide-area uplink) in SQLite.
- AI and router profile metadata in SQLite. The webview remembers the selected profile ID and sidebar layout.
- Provider credentials in the operating system's credential vault, referenced by opaque IDs.

History retention defaults to 30 days and is configurable from 1 to 3650 days. Usage history has its own retention (default 400 days) so yearly views remain possible. “Clear local history” deletes snapshots, diagnoses, forecasts, sessions, events, and measured data usage. Removing an AI profile also deletes its referenced credential.

## Data usage accounting

Usage is measured from monotonic OS interface counters on this computer, sampled while the application runs. Intervals when Zodyark is closed stay unmeasured and are never zero-filled. No packet contents are inspected. On explicit request the Linux process view reads two local ss snapshots. Socket metadata is processed in memory. The UI receives process names, IDs and rates. These are excluded from history and AI evidence. Optional whole-network usage polls the router's UPnP byte counters every minute when enabled in Settings.

## Routine network traffic

Monitoring resolves `one.one.one.one` and makes small, bounded reachability/latency checks against a maintained quorum of Cloudflare, Google, and Microsoft connectivity endpoints. The target registry, timeout, user agent, response size, and byte count are explicit in source. Zodyark does not upload collected history during monitoring.

## Optional AI traffic

Model browsing contacts models.dev only on request. Local discovery reads a loopback model list. Inference tests send a fixed prompt without observations. The normal preview contains the question, diagnosis, selected measurements and optional historical aggregates. Provider answers appear as untrusted text. See [AI configuration](ai-providers.md). The selected profile UUID is saved in webview preferences. SQLite metadata and exports are not encrypted by Zodyark.

## Router traffic

Router adapters may contact only loopback, link-local, or private-network endpoints supplied by the user or discovered over link-local SSDP. The bundled UPnP IGD adapter is credential-free, disabled by default, and labeled Experimental until verified against sanitized real-device fixtures under `fixtures/routers/`.

## Exports

CSV, JSON, and HTML reports contain only the selected period and report type. HTML output is self-contained and escaped. Review an export before sharing it because connection timing and network labels may still be personal information.
