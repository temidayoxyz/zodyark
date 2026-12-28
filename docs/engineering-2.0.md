# Zodyark 2.0.0 engineering report

**Disposition — hold public distribution.** Baseline commit `a44302a` was version 1.1.0. This work preserves the Tauri 2 shell, React application, Rust domain crates, SQLx migrations and local-first product model. No tag, release or push was performed.

## Findings and changes

| Area | Finding | Change |
|---|---|---|
| History | Ascending SQL LIMIT discarded recent observations in long periods | Indexed ranking samples across the range. Regression cases cover zero, one, small and oversized limits. |
| Forecasts | Every probe reread up to 10,000 JSON rows and wrote another forecast. Forecasts escaped normal retention. | Refresh at most once per five minutes, expire forecasts and suppress unsupported windows. Forecasts still use a heuristic rather than calibrated probabilities. |
| Monitoring | Status updates could be lost because the watch receiver was dropped. Live diagnosis and suitability could go stale. | Retain status, wake on change, update the webview from events and wait up to ten seconds for shutdown. |
| Usage | Disabled intervals could contribute to deltas. Failed persistence consumed pending buckets. | Refresh baselines, exclude Unix loopback, keep pending samples until database commit and show interval-average adapter rates. |
| AI | A preview could drift from the sent question, evidence or provider. Body reads were unbounded. | Pin reviewed evidence, invalidate on edits, bound response reads and duration, implement cancellation and credential-reference checks. Preserve the OS vault and no-redirect policy. |
| Discovery | Configuration required entering protocol and endpoint by hand | Typed presets, optional public catalog metadata, local server lists, fixed-prompt inference test, profile deletion and remembered selection. |
| Reports | Placeholder paper preview and unchecked file replacement | Show real aggregates, protect existing paths with exclusive creation and stop oversized or empty exports. |
| Interaction | Dead forecast filters, settings navigation and router test button. Activity labels had identical foreground and background. | Real horizon selection, section focus, working navigation, keyboard search and readable labels. Replaced decorative traces with measured series. |
| Packaging | Developer binding generator appeared as an installer binary | Moved generator to Cargo examples. Added manifest and tag checks, release notes, test gates and new platform icons. |

## Interaction and data changes

- Home uses a local-time greeting and a shared signal pattern from setup. The new 76 px rail preserves Settings and command search. The workspace remembers the rail state. Text uses Inter with 12 px timing labels, 13 px body copy and tabular readings.
- Home groups observed samples into 40-second averages, leaves missing bins empty and exposes the selected interval with keyboard or pointer input. Diagnosis distinguishes confidence from measured health.
- A request-scoped channel carries partial answers from Rust. Loopback tests exercise streaming and interrupted responses. No real keys were used.
- Linux process sampling compares established TCP socket counters over two seconds. It excludes ambiguous owners and resets. A manual build workflow prepares short-lived platform artifacts without publishing.

## Performance evidence

Run `python scripts/benchmark-history.py` from the repository root. One Linux run used in-memory SQLite, 172,800 synthetic rows of 500-byte payloads, a timestamp index, 10,000 results and five repetitions. The median for the old oldest-only query was 6.91 ms. The first full-range implementation took about 248 ms. Moving the count to an independent indexed subquery brought full-range selection to 106.43 ms. Full-range coverage costs more per query. At the nominal 15-second cadence the forecast path goes from about 20 reads per five minutes to one. Actual counts depend on probe duration and scheduling. This benchmark excludes JSON decoding, IPC and disk I/O.

The first measured Vite build produced a 112.22 kB gzip main JS asset. The expanded shell increased that budget to about 123 kB. The assistant remains lazy-loaded. No general CPU, memory, battery or startup improvement is claimed. Retention, long-run disk usage and large-data UI responsiveness need on-device profiling.

## Verification

- 49 Rust tests passed with the locked workspace. Includes loopback discovery, 401/429, invalid JSON, stream completion and interruption, inference success, a 12,000-observation restart and corrupt-data test, storage boundaries, counter resets, monitoring state and forecasting. Formatting and strict workspace Clippy passed.
- 12 Vitest tests passed. TypeScript checks, ESLint, Prettier and production Vite build passed. The pnpm audit reported 29 advisories before dependency updates and zero after. This does not cover Rust advisories or platform packages.
- Headless Chromium completed onboarding, all nine routes at 920 × 640 and 1180 × 760 in light and dark, and Ctrl+K navigation to provider setup. The test also toggles the sidebar, visits Settings from the icon rail and inspects a chart with the keyboard. It checks headings, page errors and horizontal overflow. Run `python scripts/smoke-ui.py` with Python Playwright, Chromium and `pnpm dev`. Screenshots use browser fixtures.
- Linux x86-64 debug and optimized builds linked. The optimized Linux build reached the native WebKitGTK window, completed all five setup steps and displayed real probe measurements in an isolated session with Xvfb and D-Bus. A private mount supplied WebKitGTK subprocesses at their expected paths. The compact panel is excluded from window-state restoration to prevent an unexpected overlay. This smoke test does not establish clean-install behavior or extended reliability.

## Remaining work

1. Run native install, upgrade, quit, tray, resume after sleep and uninstall checks on all target platforms. Verify credential vault access and notifications under denied permissions. Test local data corruption, concurrent deletion and shutdown during a flush.
2. Validate hosted provider presets against accounts and real models. The public catalog and API documentation informed setup. The catalog cannot prove availability. No real credentials were used. Streaming is opt-in for supported protocols. Structured conversational history, billed token metering and AI-generated reports remain unavailable. Generated interpretations require human review.
3. History spans this computer's networks. Full-range sampling may miss brief events. Probe loss is a failed-request fraction. Adapter traffic may include tunnels and LAN traffic. Per-process sampling is Linux-only and requires iproute2. Parser tests passed. Local sockets in this environment did not expose the required byte fields, so positive live attribution remains unverified. There is no packet inspection or active capacity test. Router counters require hardware verification.
4. Validate native accessibility and extended monitoring. Review Rust advisories, notices, dependencies and release artifacts before signing. The three-platform workflow has not been run in GitHub Actions here. There is no automatic update channel.

## Local package inspection

Tauri produced the unsigned `Zodyark_2.0.0_amd64.deb` on Debian 13. Inspection with dpkg-deb confirmed package version 2.0.0, amd64 architecture, GTK/WebKit/appindicator dependencies, desktop entry, icons and the executable. A byte comparison found only the expected three-byte change from `UNK` to `DEB` in Tauri’s package marker. The extracted executable completed onboarding in a fresh isolated profile and displayed [native measurements](screenshots/linux-2.png). The session emitted an appindicator deprecation warning. Automatic updates are not configured. This package is for local evaluation only.
