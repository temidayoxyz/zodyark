import type { Model } from "../features/assistant/providers";
import { Channel, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  AiProfile,
  AiContext,
  AiPayloadPreview,
  AiResponse,
  AppSettings,
  BootstrapState,
  ConnectionTestResult,
  Diagnosis,
  Forecast,
  LiveUsage,
  NetworkSnapshot,
  RouterProfile,
  UsagePeriod,
  UsageReport,
} from "../types-generated/contracts";

const isTauri = () => "__TAURI_INTERNALS__" in window;

const now = new Date().toISOString();

// Development-only presentation fixture. Packaged builds never fabricate
// measurements; this exists so the UI can be reviewed in a plain browser.
const usagePeriodShape: Record<
  UsagePeriod,
  { count: number; stepMs: number; base: number; hours: number }
> = {
  daily: { count: 14, stepMs: 86_400_000, base: 2_400_000_000, hours: 24 },
  weekly: { count: 12, stepMs: 7 * 86_400_000, base: 16_800_000_000, hours: 168 },
  monthly: { count: 12, stepMs: 30 * 86_400_000, base: 72_000_000_000, hours: 720 },
  yearly: { count: 5, stepMs: 365 * 86_400_000, base: 860_000_000_000, hours: 8_760 },
};

function developmentUsageReport(period: UsagePeriod): UsageReport {
  const shape = usagePeriodShape[period];
  const lastBucket = Math.floor(Date.now() / shape.stepMs) * shape.stepMs;
  const buckets = Array.from({ length: shape.count }, (_, index) => {
    const wave = 0.55 + 0.45 * Math.abs(Math.sin(index * 1.9 + 0.6));
    const rxBytes = Math.round(shape.base * wave);
    const isCurrent = index === shape.count - 1;
    return {
      start: new Date(lastBucket - (shape.count - 1 - index) * shape.stepMs).toISOString(),
      rx_bytes: rxBytes,
      tx_bytes: Math.round(rxBytes / 9),
      covered_hours: isCurrent ? Math.max(1, Math.round(shape.hours * 0.4)) : shape.hours,
      expected_hours: shape.hours,
    };
  });
  const totals = buckets.reduce(
    (sum, bucket) => ({
      rx_bytes: sum.rx_bytes + bucket.rx_bytes,
      tx_bytes: sum.tx_bytes + bucket.tx_bytes,
    }),
    { rx_bytes: 0, tx_bytes: 0 },
  );
  return {
    period,
    from: buckets[0]?.start ?? now,
    to: now,
    buckets,
    totals,
    sources: [
      {
        kind: "local_interface",
        source_id: "Wi-Fi",
        rx_bytes: totals.rx_bytes,
        tx_bytes: totals.tx_bytes,
        last_seen_at: now,
      },
    ],
    quota: null,
  };
}

const developmentBootstrap: BootstrapState = {
  settings: {
    onboarding_complete: false,
    monitoring_profile: "balanced",
    start_at_login: false,
    outage_notifications: true,
    forecast_warnings: true,
    keep_running_on_close: true,
    retention_days: 30,
    theme: "system",
    debug_logging: false,
    usage_tracking_enabled: true,
    router_usage_polling_enabled: false,
    usage_retention_days: 400,
    monthly_data_cap_gib: null,
  },
  monitoring_status: "running",
  snapshot: {
    observed_at: now,
    network_profile_id: null,
    session_id: null,
    online: true,
    interface_kind: "wifi",
    interface_label: "Development preview · Sample data",
    ipv4_available: true,
    ipv6_available: false,
    latency_ms: 34,
    latency_p95_ms: 47,
    jitter_ms: 6,
    packet_loss_percent: 0.4,
    dns_latency_ms: 23,
    http_latency_ms: 118,
    download_mbps: null,
    upload_mbps: null,
    loaded_latency_ms: null,
    raw_health_score: 86,
    health_score: 84,
    condition: "good",
    confidence: "high",
    sample_quality: {
      successful_samples: 8,
      attempted_samples: 9,
      independent_targets: 3,
      methods: ["development_preview"],
    },
  },
  diagnosis: {
    id: "development-preview",
    created_at: now,
    diagnosis_type: "healthy",
    severity: "information",
    confidence: 0.86,
    title: "Your connection is stable",
    explanation:
      "Independent checks agree and no current measurement is outside the usability thresholds.",
    evidence: [],
    recommendations: [],
    is_active: false,
    contributing_factors: [],
    limitation: "Development preview data is visible only outside packaged production builds.",
  },
  forecast: {
    generated_at: now,
    readiness: "learning",
    relevant_days: 0,
    windows: Array.from({ length: 6 }, (_, index) => ({
      starts_at: new Date(Date.now() + index * 30 * 60_000).toISOString(),
      ends_at: new Date(Date.now() + (index + 1) * 30 * 60_000).toISOString(),
      expected_score: null,
      expected_condition: "unknown",
      poor_connection_probability: 0,
      confidence: 0.1,
      likely_causes: [],
      expected_ranges: {
        score: { low: null, high: null },
        latency_ms: { low: null, high: null },
        jitter_ms: { low: null, high: null },
        packet_loss_percent: { low: null, high: null },
        download_mbps: { low: null, high: null },
      },
      comparable_period_count: 0,
      label: "Learning this network",
      algorithm_version: "internet-weather-v1",
    })),
    best_window_start: null,
    disclosure: "Zodyark is learning this network. Forecasts become available after 24 hours.",
  },
  activities: ["web_browsing", "video_meeting", "gaming", "hd_streaming", "large_download"].map(
    (activity, index) => ({
      activity: activity as BootstrapState["activities"][number]["activity"],
      score: activity === "large_download" ? null : ([96, 84, 72, 88][index] ?? null),
      condition: activity === "large_download" ? "unknown" : "good",
      confidence: "medium",
      limiting_factors:
        activity === "large_download"
          ? [
              {
                metric: "throughput",
                explanation: "Limited estimate. Run a connection test for a more complete result.",
                observed_value: null,
              },
            ]
          : [],
      observed_at: now,
      throughput_measured: false,
    }),
  ),
  ai_configured: false,
  router_configured: false,
  app_version: "2.0.0-dev",
};

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri()) return invoke<T>(command, args);
  if (!import.meta.env.DEV) throw new Error("Zodyark requires its signed desktop runtime.");
  const fallbacks: Record<string, unknown> = {
    get_bootstrap_state: developmentBootstrap,
    get_current_snapshot: developmentBootstrap.snapshot,
    get_forecast: developmentBootstrap.forecast,
    list_routers: [],
    list_ai_profiles: [],
    query_history:
      command === "query_history"
        ? Array.from({ length: 90 }, (_, i) => ({
            ...developmentBootstrap.snapshot,
            observed_at: new Date(Date.parse(now) - (89 - i) * 20000).toISOString(),
            latency_ms:
              i === 89
                ? 34
                : 13 +
                  Math.round(
                    9 * Math.sin(i * 0.22) ** 2 +
                      13 * Math.cos(i * 1.7) ** 2 +
                      23 * Math.sin(i * 0.09) ** 10 +
                      11 * Math.cos(i * 0.81),
                  ),
            jitter_ms: i === 89 ? 6 : 2 + ((i * 13) % 11),
            packet_loss_percent: i === 89 ? 0.4 : ((i * 17) % 9) / 10,
            dns_latency_ms: i === 89 ? 23 : 9 + ((i * 7) % 23),
            health_score: i === 89 ? 84 : 80 + ((i * 3) % 10),
          }))
        : [],
    query_diagnoses: [developmentBootstrap.diagnosis],
    query_usage: developmentUsageReport(
      (args?.query as { period?: UsagePeriod } | undefined)?.period ?? "daily",
    ),
  };
  if (command === "update_settings") {
    developmentBootstrap.settings = args?.settings as AppSettings;
    return developmentBootstrap.settings as T;
  }
  if (command === "run_connection_test")
    return {
      completed_at: now,
      online: true,
      latency_ms: 34,
      jitter_ms: 6,
      failed_request_percent: 0,
      dns_latency_ms: 23,
      download_mbps: null,
      upload_mbps: null,
      loaded_latency_ms: null,
      duration_ms: 850,
      bytes_transferred: 320,
      provider: "Development preview · Sample data",
      route: "IPv4",
      note: "Throughput remains unmeasured until a provider is configured.",
    } as T;
  if (!(command in fallbacks)) throw new Error("This action needs the desktop runtime.");
  return fallbacks[command] as T;
}

export const desktop = {
  bootstrap: () => call<BootstrapState>("get_bootstrap_state"),
  updateSettings: (settings: AppSettings) => call<AppSettings>("update_settings", { settings }),
  pause: () => call<void>("pause_monitoring"),
  resume: () => call<void>("resume_monitoring"),
  runTest: () => call<ConnectionTestResult>("run_connection_test"),
  history: (from: string, to: string, maxPoints = 1500) =>
    call<NetworkSnapshot[]>("query_history", { query: { from, to, max_points: maxPoints } }),
  diagnoses: (from: string, to: string, maxPoints = 100) =>
    call<Diagnosis[]>("query_diagnoses", { query: { from, to, max_points: maxPoints } }),
  forecast: () => call<Forecast>("get_forecast"),
  sampleProcessRates: () =>
    call<Array<{ pid: number; name: string; received: number; sent: number }>>(
      "sample_process_rates",
    ),
  usage: (period: UsagePeriod, from: string, to: string) =>
    call<UsageReport>("query_usage", { query: { period, from, to } }),
  routers: () => call<RouterProfile[]>("list_routers"),
  discoverModels: (endpoint: string) =>
    call<Record<string, Model[]>>("discover_models", {
      endpoint,
    }),
  cancelAi: () => call<void>("cancel_ai"),
  onRates: (handler: (rates: [string, number, number, number]) => void) =>
    isTauri()
      ? listen<[string, number, number, number]>("zodyark://rates", (event) =>
          handler(event.payload),
        )
      : Promise.resolve(() => undefined),
  onStatus: (handler: (status: BootstrapState["monitoring_status"]) => void) =>
    isTauri()
      ? listen<BootstrapState["monitoring_status"]>("zodyark://status", (event) =>
          handler(event.payload),
        )
      : Promise.resolve(() => undefined),
  onAssessment: (handler: (data: [Diagnosis, BootstrapState["activities"]]) => void) =>
    isTauri()
      ? listen<[Diagnosis, BootstrapState["activities"]]>("zodyark://assessment", (event) =>
          handler(event.payload),
        )
      : Promise.resolve(() => undefined),
  aiProfiles: () => call<AiProfile[]>("list_ai_profiles"),
  saveAiProfile: (profile: AiProfile, apiKey?: string) =>
    call<AiProfile>("save_ai_profile", { input: { profile, api_key: apiKey ?? null } }),
  deleteAiProfile: (id: string) => call<void>("delete_ai_profile", { id }),
  previewAi: (profile: AiProfile, context: AiContext) =>
    call<AiPayloadPreview>("preview_ai_payload", { profile, context }),
  askAi: (profileId: string, context: AiContext, onDelta?: (delta: string) => void) => {
    const output = new Channel<string>();
    output.onmessage = onDelta ?? (() => undefined);
    return call<AiResponse>("ask_ai", { profileId, context, output });
  },
  clearHistory: () => call<void>("clear_history"),
  exportReport: (request: Record<string, unknown>) => call<string>("export_report", { request }),
  onSnapshot: (handler: (snapshot: NetworkSnapshot) => void) =>
    isTauri()
      ? listen<NetworkSnapshot>("zodyark://snapshot", (event) => handler(event.payload))
      : Promise.resolve(() => undefined),
  onForecast: (handler: (forecast: Forecast) => void) =>
    isTauri()
      ? listen<Forecast>("zodyark://forecast", (event) => handler(event.payload))
      : Promise.resolve(() => undefined),
  onUsage: (handler: (usage: LiveUsage) => void) =>
    isTauri()
      ? listen<LiveUsage>("zodyark://usage", (event) => handler(event.payload))
      : Promise.resolve(() => undefined),
  onNavigate: (handler: (page: string) => void) =>
    isTauri()
      ? listen<string>("zodyark://navigate", (event) => handler(event.payload))
      : Promise.resolve(() => undefined),
};
