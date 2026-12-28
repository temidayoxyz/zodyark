import { useEffect, useState } from "react";
import {
  Globe,
  Video,
  Gamepad2,
  Tv,
  Download,
  ChevronRight,
  FlaskConical,
  Pause,
  Play,
  RefreshCw,
} from "lucide-react";
import { useMutation } from "@tanstack/react-query";
import { Performance } from "./Performance";
import { InlineError } from "../../components/InlineError";
import { desktop } from "../../lib/desktop";
import { clockTime, confidenceLabel, metric, relativeTime, titleCase } from "../../lib/format";
import type { BootstrapState, NetworkSnapshot } from "../../types-generated/contracts";
import type { PageId } from "../../stores/ui-store";

interface OverviewProps {
  state: BootstrapState;
  recentSnapshots: NetworkSnapshot[];
  onNavigate: (page: PageId) => void;
  onRefresh: () => void;
}

const activityNames: Record<string, string> = {
  web_browsing: "Browsing",
  voice_call: "Voice call",
  video_meeting: "Video meeting",
  gaming: "Gaming",
  hd_streaming: "HD streaming",
  uhd_streaming: "UHD streaming",
  large_download: "Large download",
  cloud_backup: "Cloud backup",
};

export function OverviewPage({ state, recentSnapshots, onNavigate, onRefresh }: OverviewProps) {
  const { snapshot, diagnosis, forecast, activities, monitoring_status: monitoring } = state;
  const [hour, setHour] = useState(() => new Date().getHours());
  useEffect(() => {
    const timer = setInterval(() => setHour(new Date().getHours()), 60000);
    return () => clearInterval(timer);
  }, []);
  const [rates, setRates] = useState<[string, number, number, number]>();
  useEffect(() => {
    if (!state.settings.usage_tracking_enabled) return;
    const listener = desktop.onRates(setRates);
    return () => {
      void listener.then((stop) => stop());
    };
  }, [state.settings.usage_tracking_enabled]);
  const test = useMutation({ mutationFn: desktop.runTest, onSuccess: onRefresh });
  const toggle = useMutation({
    mutationFn: monitoring === "paused" ? desktop.resume : desktop.pause,
    onSuccess: onRefresh,
  });
  const future =
    forecast.windows.find((window) => window.poor_connection_probability >= 0.45) ??
    forecast.windows[0];
  return (
    <div className="page overview-page">
      <header className="page-header">
        <div className="folds" aria-hidden="true">
          {Array.from({ length: 17 }, (_, i) => (
            <i key={i} style={{ left: i * 5 + "%", top: i * 4 + "%" }} />
          ))}
        </div>
        <div>
          <div className="network-line">
            <h1 className="page-title">
              Good {hour < 12 ? "morning" : hour < 18 ? "afternoon" : "evening"}
            </h1>
          </div>
          <p className="page-subtitle">
            {snapshot.interface_label ?? "Current network"} · Updated{" "}
            {relativeTime(snapshot.observed_at)}
          </p>
        </div>
        <div className="header-actions">
          <button className="button" onClick={() => toggle.mutate()} disabled={toggle.isPending}>
            {monitoring === "paused" ? <Play size={15} /> : <Pause size={15} />}
            {monitoring === "paused" ? "Resume" : "Pause"}
          </button>
          <button
            className="button primary"
            onClick={() => test.mutate()}
            disabled={test.isPending}
          >
            <RefreshCw className={test.isPending ? "spin" : ""} size={15} />
            {test.isPending ? "Testing…" : "Run test"}
          </button>
        </div>
      </header>
      {toggle.isError && <InlineError error={toggle.error} retry={() => toggle.mutate()} />}
      {test.isError && <InlineError error={test.error} retry={() => test.mutate()} />}
      {test.data && (
        <div className="test-result" role="status">
          <FlaskConical size={17} />
          <div>
            <strong>Connection test completed</strong>
            <span>
              {metric(test.data.latency_ms, " ms")} latency · {metric(test.data.jitter_ms, " ms")}{" "}
              variation · {(test.data.bytes_transferred / 1024).toFixed(1)} KB transferred
            </span>
            <small>{test.data.note}</small>
          </div>
        </div>
      )}

      <Performance
        snapshot={snapshot}
        history={recentSnapshots}
        diagnose={() => onNavigate("diagnosis")}
      />
      <div className="overview-grid">
        <section className="surface activity-surface">
          <div className="surface-heading">
            <div>
              <h2>Activity readiness</h2>
            </div>
            <button className="section-link" onClick={() => onNavigate("diagnosis")}>
              Details <ChevronRight size={14} />
            </button>
          </div>
          <div className="activity-list">
            {activities.slice(0, 5).map((item) => (
              <div className="activity-row" key={item.activity}>
                <span>
                  {(() => {
                    const Icon =
                      (
                        {
                          web_browsing: Globe,
                          video_meeting: Video,
                          gaming: Gamepad2,
                          hd_streaming: Tv,
                          large_download: Download,
                        } as Record<string, typeof Globe>
                      )[item.activity] ?? Globe;
                    return <Icon size={15} />;
                  })()}
                  {activityNames[item.activity] ?? titleCase(item.activity)}
                </span>
                <div className="activity-track">
                  <i style={{ width: `${item.score ?? 0}%` }} className={`fit-${item.condition}`} />
                </div>
                <strong className={`fit-${item.condition}`}>{titleCase(item.condition)}</strong>
              </div>
            ))}
          </div>
          {!activities.some((item) => item.throughput_measured) && (
            <div className="surface-note">
              Capacity-sensitive activities are limited estimates until a throughput provider is
              configured.
            </div>
          )}
        </section>
        <section className="surface traffic-panel">
          <div className="surface-heading">
            <h2>{snapshot.download_mbps !== null ? "Throughput" : "Adapter traffic"}</h2>
            <button className="section-link" onClick={() => onNavigate("usage")}>
              Data usage <ChevronRight size={14} />
            </button>
          </div>
          {snapshot.download_mbps !== null ? (
            <p>{metric(snapshot.download_mbps, " Mbps", 1)} download</p>
          ) : !state.settings.usage_tracking_enabled ? (
            <p>Usage tracking is off.</p>
          ) : rates ? (
            <p>
              ↓ {rates[1].toFixed(2)} Mbps · ↑ {rates[2].toFixed(2)} Mbps
              <br />
              {rates[3]}s average at {clockTime(rates[0])}. Virtual adapters may overlap.
            </p>
          ) : (
            <p>Waiting for two adapter samples.</p>
          )}
        </section>
        <section className="surface diagnosis-summary">
          <div className="surface-heading">
            <div>
              <h2>Diagnosis</h2>
              <p>Deterministic diagnosis</p>
            </div>
            <button className="section-link" onClick={() => onNavigate("diagnosis")}>
              View evidence <ChevronRight size={13} />
            </button>
          </div>
          <div className={`finding-marker severity-${diagnosis.severity}`} />
          <div className="finding-content">
            <span>{Math.round(diagnosis.confidence * 100)}% confidence</span>
            <h3>{diagnosis.title}</h3>
            <p>{diagnosis.explanation}</p>
            {diagnosis.contributing_factors.length > 0 && (
              <small>
                Also observed: {diagnosis.contributing_factors.map(titleCase).join(", ")}
              </small>
            )}
          </div>
        </section>
        <section className="surface forecast-summary">
          <svg aria-hidden="true" viewBox="0 0 340 120" preserveAspectRatio="none">
            {Array.from({ length: 29 }, (_, i) => (
              <path
                key={i}
                d={`M-10 ${72 + i * 3} C100 ${-50 + i * 7} 170 ${200 - i * 4} 360 ${i * 4}`}
              />
            ))}
          </svg>
          <div className="surface-heading">
            <div>
              <h2>Internet Weather</h2>
            </div>
            <button className="section-link" onClick={() => onNavigate("weather")}>
              Forecast <ChevronRight size={13} />
            </button>
          </div>
          {forecast.readiness === "learning" ? (
            <div className="learning-block">
              <div>
                <strong>Learning patterns</strong>
                <p>{forecast.disclosure}</p>
                <small>{forecast.relevant_days} relevant days recorded</small>
              </div>
            </div>
          ) : future ? (
            <div className="forecast-callout">
              <span>{Math.round(future.poor_connection_probability * 100)}%</span>
              <div>
                <strong>
                  {future.label} around {clockTime(future.starts_at)}
                </strong>
                <p>
                  {confidenceLabel(future.confidence)} · Based on {future.comparable_period_count}{" "}
                  comparable periods.
                </p>
              </div>
            </div>
          ) : null}
        </section>
        <section className="surface recent-surface">
          <div className="surface-heading">
            <div>
              <h2>Recent observations</h2>
              <p>State changes and evidence</p>
            </div>
            <button className="section-link" onClick={() => onNavigate("timeline")}>
              Full timeline <ChevronRight size={13} />
            </button>
          </div>
          <div className="recent-list">
            {recentSnapshots
              .slice(-4)
              .reverse()
              .map((item, index) => (
                <div className="recent-row" key={`${item.observed_at}-${index}`}>
                  <span className={`recent-dot state-${item.condition}`} />
                  <time>{clockTime(item.observed_at)}</time>
                  <strong>{titleCase(item.condition)}</strong>
                  <em>{metric(item.latency_ms, " ms")} latency</em>
                </div>
              ))}
            {recentSnapshots.length === 0 && (
              <p className="empty-copy">New observations will appear as monitoring continues.</p>
            )}
          </div>
        </section>
      </div>
    </div>
  );
}
