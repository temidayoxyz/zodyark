# Privacy and data flow

Zodyark is local-first: no account, telemetry, analytics SDK, hosted backend, or automatic AI request exists.

## Stored locally

- Timestamped connection snapshots, diagnoses, forecasts, sessions, and user settings in SQLite.
- AI and router profile metadata in SQLite.
- Provider credentials in the operating system's credential vault, referenced by opaque IDs.

History retention defaults to 30 days and is configurable from 1 to 3650 days. “Clear local history” deletes snapshots, diagnoses, forecasts, sessions, and events. Removing an AI profile also deletes its referenced credential.

## Routine network traffic

Monitoring resolves `one.one.one.one` and makes small, bounded reachability/latency checks against a maintained quorum of Cloudflare, Google, and Microsoft connectivity endpoints. The target registry, timeout, user agent, response size, and byte count are explicit in source. Zodyark does not upload collected history during monitoring.

## Optional AI traffic

AI traffic occurs only when the user chooses a profile and submits a request. The payload preview shows exactly which current/recent measurements and diagnosis fields will be sent. External endpoints require HTTPS. Ollama and LM Studio may use loopback HTTP. Responses are treated as untrusted Markdown and sanitized before display.

## Router traffic

Router adapters may contact only loopback, link-local, or private-network endpoints supplied by the user. No router adapter is enabled by default, and no hardware-specific capability is claimed in 1.0.

## Exports

CSV, JSON, and HTML reports contain only the selected period and report type. HTML output is self-contained and escaped. Review an export before sharing it because connection timing and network labels may still be personal information.
