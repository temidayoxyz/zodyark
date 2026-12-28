# Zodyark 2.0 design system

## Purpose

Help someone decide whether a connection can support a task, inspect the evidence, then explain or share a finding. Start with the observation and its time. Keep diagnosis, forecast and provider interpretation visually and verbally distinct. Use specific labels such as “Offline samples” instead of inferring elapsed downtime.

## Identity and layout

The connected Z links two terminals through a central observation point. The dark tile, mint route and periwinkle terminal survive small sizes. The source of truth is `apps/desktop/src-tauri/icons/source.svg`. Brand imports that source. Run `pnpm --dir apps/desktop exec tauri icon src-tauri/icons/source.svg` from the root to regenerate package icons. Check 16, 32 and 128 px renderings on both OS themes. Reserve the mark for identity.

The main window opens at 1180 × 760 with native chrome and a minimum of 920 × 640. The left rail is 214 px wide, narrowing to 178 px at 1040. The sidebar toggle or Ctrl/Command + backslash switches to a 76 px icon rail. Keep the current route marked with aria-current and a contrasting background. Every icon keeps a label and native tooltip when collapsed. Settings stays pinned below the other destinations. Use the 380 × 600 compact window for tray checks. It has no title bar and hides on focus loss.

The inset scroll region has 21 px corners. Secondary pages center at up to 1220 px. Home fills the workspace at large widths. Use 24 px page padding, reduced to 17 px at smaller widths. Use 10–14 px within groups and 20 px below headers. Keep tables horizontally scrollable. Avoid fixed heights on explanatory copy.

## Tokens

Inter Variable with system fallbacks is the interface typeface. Page titles use 29 px at weight 605 with −0.042em tracking. Home greets the user in local time at 27–38 px. Keep the greeting unpersonalized. Use 16 px section headings, 13 px controls and body copy, and 12 px secondary timing and table text. Primary readings use 27–40 px tabular numerals with smaller units. Units travel with the numeric value.

| Semantic variable | Light | Dark |
|---|---|---|
| canvas | #f2f5f2 | #101613 |
| surface | #ffffff | #19221d |
| surface-raised | #f5f7f4 | #222f28 |
| text-primary | #101c16 | #f3fbf6 |
| text-secondary | #506259 | #becdc4 |
| text-muted | #617168 | #9bafa3 |
| border | #e0e8e2 | #293830 |
| border-strong | #bccbc1 | #486153 |
| accent | #91e9ac | #91e9ac |
| excellent / good | #067558 / #13754b | #39c984 / #71c96b |
| fair | #90600d | #e0ae42 |
| poor / critical | #b44426 / #bc3044 | #ec7458 / #e24d4d |

The desktop package loads base styles from `src/styles/global.css` and the final palette and component rules from `src/styles/forest.css`. System defaults follow prefers-color-scheme unless explicitly overridden with data-theme. The ink rail stays dark in both modes. Surfaces use 18 px corners and a low shadow. Reserve the signal-line gradient for onboarding and Home. Use the green and blue field for diagnostic confidence. The command overlay uses a translucent scrim and 5 px blur. Keep glass away from charts and tables. Print previews retain paper colors.

## Components and navigation

- Primary buttons use deep green with white text, 36 px minimum height and pill corners. Use neutral buttons for secondary actions. Deletion has explicit confirmation. Disable duplicate submissions while pending.
- The keyboard palette opens with Ctrl+K or Command+K. Filter by visible route name, Enter opens the first result, Escape dismisses. Radix owns dialog focus. Provide a labeled trigger and focus return.
- The Home chart groups available observations into 45 consecutive 40-second intervals ending at the latest observation. Select a metric tile or choose Health from the chart menu. Hover or use the focused chart’s arrow keys to inspect an interval. Mini bars show up to 14 available readings. Leave missing intervals blank. A dotted dial shows health out of 100. Diagnosis uses a separate percentage dial for confidence in the finding.
- Use short labels and remove captions that repeat headings. Keep permission explanations, sampling limits and AI destination details. Keep decorative signal lines out of the accessibility tree.
- Internet Weather uses half-hour windows and a selectable horizon. Keep confidence and history limits adjacent to risk. Timeline separates score and latency scales. Data usage distinguishes adapter and gateway sources. Diagnosis shows evidence alongside suggested actions.
- Router is optional and experimental. Reports displays local statistics before format selection. Assistant separates evidence, destination and output. Settings groups monitoring, notifications, appearance and storage, usage and deletion. Keep onboarding functional without a key or router.

## Data and feedback

Health uses a fixed 0–100 axis in teal (#20ac90). Latency uses a separate right axis in periwinkle (#8793ec). Always label values and provide table access. uPlot handles range inspection. Disconnect ResizeObserver and destroy plots on unmount. Timeline displays at most 1,800 sampled readings and the latest 100 in the table. Count sampled failures as observations. Use nearest-rank percentiles and require 20 latency readings for P95. A missing value stays unavailable. Never turn it into a zero measurement or fill an empty trace with illustrative data.

Show progress during queries, a reason when data is insufficient, and a recovery action for transient failures. Use role=status for confirmations and role=alert for failures. Provider discovery should say which server or directory will be contacted. Preview the actual request body. Question, provider or range edits require a fresh preview. Keep the reviewed sample frozen as monitoring advances. Render generated answers as text, identify the model, and keep privileged operations outside model control.

## Interaction and review

Use short color transitions (140 ms for rail buttons). Respect reduced motion across animations and scrolling. Keep keyboard focus visible with a 2 px outline. Do not encode success, risk or selection by hue alone. Target WCAG AA contrast, including muted labels and both states of a switch. Check keyboard-only traversal, high DPI, long identifiers, no history, offline states and narrow desktop layouts before release. Validate both themes on native webviews. An automated test of markup alone cannot establish visual accessibility.
