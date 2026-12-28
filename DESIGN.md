# Zodyark 2.0 design system

## Purpose

Help someone decide whether a connection can support a task, inspect the evidence, then explain or share a finding. Start with the observation and its time. Keep diagnosis, forecast and provider interpretation visually and verbally distinct. Use specific labels such as “Offline samples” instead of inferring elapsed downtime.

## Identity and layout

The connected Z links two terminals through a central observation point. The dark tile, mint route and periwinkle terminal survive small sizes. The source of truth is `apps/desktop/src-tauri/icons/source.svg`. Brand imports that source. Run `pnpm --dir apps/desktop exec tauri icon src-tauri/icons/source.svg` from the root to regenerate package icons. Check 16, 32 and 128 px renderings on both OS themes. Reserve the mark for identity.

The main window opens at 1180 × 760 with native chrome and a minimum of 920 × 640. The left rail is 214 px wide, narrowing to 178 px at 1040. Keep the current route marked with a mint indicator, tinted background and aria-current. Labels remain visible at desktop widths. Use the 380 × 600 compact window for tray checks. It has no title bar and hides on focus loss.

The scrollable main region centers a page up to 1220 px wide. Use 25 px top and 30 px horizontal page padding, reduced to 22 px horizontally at smaller widths. Use gaps of 8–12 px inside related groups and 24 px between header and content. Keep tables horizontally scrollable. Avoid fixed heights on explanatory copy.

## Tokens

Inter Variable with system fallbacks is the interface typeface. Page headings use 25 px, weight 690 and tight tracking. Brand uses 19 px. Primary measurements use 21 px tabular numerals. Use 12–13 px for labels and 11 px for secondary timing. Units travel with the numeric value.

| Semantic variable | Light | Dark |
|---|---|---|
| canvas | #eff3f8 | #0c111b |
| surface | #ffffff | #141d2c |
| surface-raised | #f6f9fd | #1a2638 |
| text-primary | #142134 | #eaf1fb |
| text-secondary | #506076 | #b5c2d6 |
| text-muted | #596b80 | #99aaca |
| border | #dae2eb | #293649 |
| border-strong | #b9c7d7 | #435671 |
| accent | #71ead0 | #71ead0 |
| excellent / good | #067558 / #167050 | #39c984 / #71c96b |
| fair | #90600d | #e0ae42 |
| poor / critical | #b44426 / #bc3044 | #ec7458 / #e24d4d |

Use CSS variables in `src/styles/global.css` relative to the desktop package. System defaults follow prefers-color-scheme unless explicitly overridden with data-theme. The ink rail stays dark in both modes. Surfaces use a 1 px border, 16 px corners and low shadow. The command overlay uses a translucent scrim and 5 px blur. Keep glass away from charts and tables. Print previews retain paper colors.

## Components and navigation

- Primary buttons use mint with dark ink, 36 px minimum height and 9 px corners. Use neutral buttons for secondary actions. Deletion has explicit confirmation. Disable duplicate submissions while pending.
- The keyboard palette opens with Ctrl+K or Command+K. Filter by visible route name, Enter opens the first result, Escape dismisses. Radix owns dialog focus. Provide a labeled trigger and focus return.
- Overview prioritizes the score and diagnosis. Recent stability uses at least three scores and a spread of up to ten points. The five tinted metric surfaces use 14 px corners and 13 px padding. Arrows compare adjacent available readings. Adapter Mbps measures average traffic across the named interval.
- Internet Weather uses half-hour windows and a selectable horizon. Keep confidence and history limits adjacent to risk. Timeline separates score and latency scales. Data usage distinguishes adapter and gateway sources. Diagnosis shows evidence alongside suggested actions.
- Router is optional and experimental. Reports displays local statistics before format selection. Assistant separates evidence, destination and output. Settings groups monitoring, notifications, appearance and storage, usage and deletion. Keep onboarding functional without a key or router.

## Data and feedback

Health uses a fixed 0–100 axis in teal (#20ac90). Latency uses a separate right axis in periwinkle (#8793ec). Always label values and provide table access. uPlot handles range inspection. Disconnect ResizeObserver and destroy plots on unmount. Timeline displays at most 1,800 sampled readings and the latest 100 in the table. Count sampled failures as observations. Use nearest-rank percentiles and require 20 latency readings for P95. A missing value stays unavailable. Never turn it into a zero measurement or fill an empty trace with illustrative data.

Show progress during queries, a reason when data is insufficient, and a recovery action for transient failures. Use role=status for confirmations and role=alert for failures. Provider discovery should say which server or directory will be contacted. Preview the actual request body. Question, provider or range edits require a fresh preview. Keep the reviewed sample frozen as monitoring advances. Render generated answers as text, identify the model, and keep privileged operations outside model control.

## Interaction and review

Use short color transitions (140 ms for rail buttons). Respect reduced motion across animations and scrolling. Keep keyboard focus visible with a 2 px outline. Do not encode success, risk or selection by hue alone. Target WCAG AA contrast, including muted labels and both states of a switch. Check keyboard-only traversal, high DPI, long identifiers, no history, offline states and narrow desktop layouts before release. Validate both themes on native webviews. An automated test of markup alone cannot establish visual accessibility.
