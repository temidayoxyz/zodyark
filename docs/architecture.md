# Architecture

```mermaid
flowchart LR
    UI["React desktop + compact UI"] -->|"typed Tauri commands/events"| APP["Desktop coordinator"]
    APP --> SUP["Monitoring supervisor"]
    SUP --> PROBE["DNS / TCP / HTTPS probes"]
    SUP --> CORE["Scoring + activity fit"]
    SUP --> DX["Deterministic diagnosis"]
    SUP --> WX["Local statistical forecast"]
    SUP --> DB["SQLite / SQLx"]
    APP --> REPORT["CSV / JSON / HTML reports"]
    APP --> ROUTER["Capability-gated router adapters"]
    APP --> AI["Opt-in provider adapters"]
    AI --> VAULT["OS credential vault"]
```

`zodyark-core` owns stable domain contracts, scoring, activity fit, settings, structured errors, and pure data-usage aggregation. `zodyark-probes` performs bounded network I/O. `zodyark-diagnostics` and `zodyark-forecast` are deterministic consumers of snapshots. `zodyark-storage` is the only database owner. `zodyark-router` defines a truthful capability interface, including the credential-free UPnP IGD byte-counter adapter. `zodyark-ai` validates and calls explicitly configured providers. `zodyark-platform` owns native secret storage and OS interface byte counters. `zodyark-reports` produces escaped portable exports.

The desktop crate coordinates those boundaries, owns one cancellable monitoring supervisor, emits UI events, manages lifecycle integration, and exposes commands. The frontend never calculates health, diagnosis, forecast, or usage-aggregation results.

## Monitoring cadence

Data Saver, Balanced, and Detailed profiles sample approximately every 60, 15, and 5 seconds. Each observation uses independent targets and records attempted/successful samples, method names, and target count. Missing metrics remain `null`; they are never replaced with zero.

## Data usage pipeline

Interface byte counters are sampled at most every 30 seconds (also while monitoring is paused), delta-accumulated into hour-aligned buckets by the pure `UsageAccumulator`, flushed to SQLite at most every 5 minutes, and aggregated in Rust into local-calendar daily, weekly, monthly, and yearly buckets. Optional router WAN totals arrive from UPnP IGD polling (60 s collect, rate-limited discovery) through the same accumulator. Counter resets and closed-app intervals produce gaps, never fabricated deltas; a crash loses at most one flush interval.

## Failure model

All public command failures serialize as `AppError` with a stable code, category, safe detail, user message, and retryability. Probe failures contribute evidence instead of crashing the supervisor. Database failures are surfaced and logged without exposing secrets.
