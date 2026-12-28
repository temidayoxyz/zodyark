<p align="center"><img src="apps/desktop/src-tauri/icons/128x128.png" width="84" alt="Zodyark"></p>

# Zodyark 2.0

Zodyark records how your internet connection behaves over time. Check whether delays coincide with failed requests, compare usage across adapters, and prepare a local report for your provider. Monitoring, diagnosis, charts and forecasting work without an account or AI service.

**2.0.0 is a release candidate in this tree.** See [release notes](docs/releases/v2.0.0.md) and [published versions](https://github.com/temidayoxyz/zodyark/releases). Verify the tag and platform before installing. Older releases have a different interface.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/overview-2-dark.png">
  <img alt="Zodyark 2.0 development preview with health score, probe metrics and diagnosis" src="docs/screenshots/overview-2-light.png">
</picture>

*Captured from the 2.0 frontend with the development fixture. Values are illustrative. [First launch](docs/screenshots/onboarding.png) · [Collapsed rail](docs/screenshots/compact-rail.png) · [Diagnosis](docs/screenshots/diagnosis.png) · [Dark theme](docs/screenshots/overview-2-dark.png) · [Provider setup](docs/screenshots/assistant-2.png)*

## Install and start

The build matrix targets Windows x64 (NSIS and MSI), macOS Intel and Apple silicon (app and DMG), and Linux x64 (Debian package and AppImage). Check the [engineering report](docs/engineering-2.0.md) for validation scope. An unsigned development package is unsuitable for managed deployment.

- On Windows, choose the matching setup executable or MSI from a verified release. Normal checks require no administrator access.
- On macOS, open the matching notarized disk image and copy Zodyark into Applications.
- On Debian-based Linux, install a trusted local package with `sudo apt install ./Zodyark_2.0.0_amd64.deb`. Package installation requires system privileges. Run the application as your regular user.

On first launch, choose monitoring preferences. Allow outbound DNS, TCP and HTTPS checks on networks you are authorized to monitor. Notifications and start at login are optional. No packet capture driver is needed. Closing the window can keep Zodyark in the tray. Choose Quit to stop the process.

## Investigate a connection

1. **Overview** shows a score out of 100, probe latency, variation, failed checks and resolver timing. Select a metric to chart 30 minutes of interval averages. Use the arrow keys on the chart to inspect values. When usage tracking is on, wait for two adapter samples to see transfer rates. These rates describe traffic and cannot establish maximum connection speed.
2. **Diagnosis** explains which observations support a finding. A failed probe can reflect a blocked destination. It cannot identify a responsible party by itself.
3. **Timeline** covers one hour through 30 days. Drag to zoom, double-click to reset or use the latest-samples table. Summaries describe sampled observations. Unobserved periods do not count as downtime.
4. **Data usage** groups local counters by adapter and period. A monthly cap is optional. On Linux with iproute2, sample visible TCP connections by process for two seconds. The result excludes shared sockets, UDP and connections absent from either sample. Virtual interfaces and router totals may overlap. Experimental gateway polling requires opt-in and compatible UPnP hardware.
5. **Internet Weather** estimates risk in half-hour windows from this computer's history. Allow at least a day and enough comparable samples. Switching networks can confound the estimate.
6. **Reports** exports CSV measurements or JSON and self-contained HTML summaries. Choose a new filename. Narrow the range if it contains 10,000 or more observations.

Use Ctrl+K or Command+K to find any view. Use the sidebar toggle or Ctrl/Command + backslash to switch between labels and icons. Settings includes system, light and dark themes, retention and deletion. Pausing connection checks leaves usage tracking active until disabled separately.

## Optional AI

Open Assistant, add a provider and verify the full endpoint. For Ollama, start the local server with an installed model and select **List local models**. For LM Studio, load a model and enable its local server. For a hosted provider, browse models.dev or enter a supported text model manually. Add the API key in the password field. The selected profile becomes the default.

Enable streaming when creating a compatible profile to see the response as it arrives. Stop cancels the pending request. The inference test sends a fixed prompt without measurements and can incur charges. For analysis, select current evidence or add a sampled 24-hour or seven-day summary. Preview the payload, check the destination and send explicitly. Avoid putting sensitive details in the question. See [provider configuration](docs/ai-providers.md).

## Privacy

Rust manages the OS credential vault and stores history and profile metadata in `zodyark.db` in the Tauri application data directory for `xyz.temidayo.zodyark`. SQLite is not encrypted by Zodyark. Use disk encryption and protect backups. Routine probes reveal your IP to their destinations. Catalog browsing, local discovery and inference have separate user actions. Review reports before sharing. See [data flows](docs/privacy.md) and [security reporting](SECURITY.md).

## Build from source

Install Git, current Node.js LTS, pnpm 11.9.0, stable Rust with rustfmt and Clippy, and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS. Windows needs MSVC and WebView2. macOS needs Xcode tools. Linux needs GTK 3, WebKitGTK 4.1, appindicator, librsvg, a Secret Service implementation and packaging tools.

```sh
git clone https://github.com/temidayoxyz/zodyark.git
cd zodyark
pnpm install --frozen-lockfile
pnpm tauri:dev
```

Run `pnpm dev` only for frontend development. Its browser fixture cannot perform native monitoring. Use `pnpm check` for formatting, lint, type checks and tests. Rust integration tests bind a temporary loopback socket. Run `pnpm build` for frontend assets and `pnpm tauri:build` for native bundles under `target/release/bundle`. See [release checklist](docs/release.md).

React, TypeScript, TanStack Query, Zustand and uPlot live in `apps/desktop/src`. The Tauri coordinator in `apps/desktop/src-tauri` owns commands, events, tray and lifecycle. Workspace crates isolate probes, OS counters, scoring, diagnosis, forecasting, SQLx storage, reports, routers and optional inference. Regenerate changed Rust DTOs with `pnpm bindings:generate`.

## Troubleshooting and contributing

- Missing readings may mean blocked probes, sleeping adapters or insufficient history. Check OS network permissions and run the manual test.
- If keys fail to save, unlock the OS vault. Check the endpoint, model access, server port and provider limits before retrying inference.
- If startup fails after an interruption, quit fully and back up the application data directory including SQLite sidecar files before attempting repair. See [troubleshooting](docs/troubleshooting.md).

Read [CONTRIBUTING](CONTRIBUTING.md) and [DESIGN](DESIGN.md). Include tests and sanitized reproductions with changes. Keep real network identifiers and API keys out of fixtures and issues.

Dual licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). See [third-party notices](THIRD_PARTY_NOTICES.md).
