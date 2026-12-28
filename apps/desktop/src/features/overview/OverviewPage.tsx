import { useEffect, useState } from "react";
import { Activity, ChevronRight, FlaskConical, Moon, Pause, Play, RefreshCw } from "lucide-react";
import { useMutation } from "@tanstack/react-query";
import { ConditionPill } from "../../components/ConditionPill";
import { InlineError } from "../../components/InlineError";
import { MetricCard } from "../../components/MetricCard";
import { ObservationRibbon } from "../../components/ObservationRibbon";
import { Sparkline } from "../../components/Sparkline";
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
  const scores = recentSnapshots.flatMap((p) => (p.health_score === null ? [] : [p.health_score]));
  const stable = scores.length < 3 ? null : Math.max(...scores) - Math.min(...scores) <= 10;
  const explanation =
    snapshot.health_score === null
      ? "Gathering enough evidence to score this connection."
      : diagnosis.explanation;

  return (
    <div className="page overview-page">
      <header className="page-header">
        <div>
          <div className="network-line">
            <h1 className="page-title">{snapshot.interface_label ?? "Current network"}</h1>
          </div>
          <p className="page-subtitle">
            Updated {relativeTime(snapshot.observed_at)} ·{" "}
            {snapshot.sample_quality.independent_targets} independent targets
          </p>
        </div>
        <div className="header-actions">
          <button
            className="icon-button"
            aria-label="Theme settings"
            onClick={() => onNavigate("settings")}
          >
            <Moon size={16} />
          </button>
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
            {test.isPending ? "Testing…" : "Run connection test"}
          </button>
        </div>
      </header>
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

      <section className="primary-status surface">
        <div className="score-cluster">
          <div className="score-label">
            <ConditionPill condition={snapshot.condition} />
            <span>{titleCase(snapshot.confidence)} confidence</span>
          </div>
          <div className={`score-number state-${snapshot.condition}`}>
            {snapshot.health_score === null ? "—" : Math.round(snapshot.health_score)}
            <span>/100</span>
          </div>
          <p>{explanation}</p>
        </div>
        <div className="ribbon-cluster">
          <ObservationRibbon
            condition={snapshot.condition}
            stable={stable}
            forecastRisk={
              forecast.readiness === "learning"
                ? null
                : (forecast.windows[0]?.poor_connection_probability ?? null)
            }
          />
          <div className="mini-history">
            <span>Last 30 minutes</span>
            <Sparkline
              label="Health score over the last 30 minutes"
              values={recentSnapshots
                .map((item) => item.health_score)
                .filter((value): value is number => value !== null)}
            />
          </div>
        </div>
      </section>

      <section className="metrics-row surface" aria-label="Current measurements">
        <MetricCard
          label="Latency"
          samples={recentSnapshots.flatMap((p) => (p.latency_ms === null ? [] : [p.latency_ms]))}
          value={metric(snapshot.latency_ms, " ms")}
          description="Time for a small request to make a round trip. Lower is better for calls and games."
          freshness={relativeTime(snapshot.observed_at)}
        />
        <MetricCard
          label="Jitter"
          samples={recentSnapshots.flatMap((p) => (p.jitter_ms === null ? [] : [p.jitter_ms]))}
          value={metric(snapshot.jitter_ms, " ms")}
          description="How much response time changes between checks. High variation can make live audio unstable."
          freshness={relativeTime(snapshot.observed_at)}
        />
        <MetricCard
          label="Probe loss"
          samples={recentSnapshots.flatMap((p) =>
            p.packet_loss_percent === null ? [] : [p.packet_loss_percent],
          )}
          value={metric(snapshot.packet_loss_percent, "%", 1)}
          description="The share of independent checks that did not complete. Missing requests can interrupt live traffic."
          freshness={relativeTime(snapshot.observed_at)}
        />
        <MetricCard
          label="DNS"
          samples={recentSnapshots.flatMap((p) =>
            p.dns_latency_ms === null ? [] : [p.dns_latency_ms],
          )}
          value={metric(snapshot.dns_latency_ms, " ms")}
          description="Time to translate a configured test name into an internet address. Zodyark does not collect browsing queries."
          freshness={relativeTime(snapshot.observed_at)}
        />
        {state.settings.usage_tracking_enabled && snapshot.download_mbps === null ? (
          <MetricCard
            label="Adapter traffic"
            value={
              rates ? (
                <div className="traffic-rate">
                  ↓ {rates[1].toFixed(2)}
                  <br />↑ {rates[2].toFixed(2)} Mbps
                </div>
              ) : (
                "Sampling…"
              )
            }
            description="Average receive and transmit rates across adapters. Virtual interfaces may overlap. This measures usage, not line capacity."
            freshness={
              rates ? clockTime(rates[0]) + " · " + rates[3] + "s avg" : "after two samples"
            }
          />
        ) : (
          <MetricCard
            label="Throughput"
            value={
              snapshot.download_mbps === null
                ? "Not measured"
                : metric(snapshot.download_mbps, " Mbps", 1)
            }
            description="Capacity is only shown after a connection test with a configured throughput provider."
            freshness={
              snapshot.download_mbps === null ? "on request" : relativeTime(snapshot.observed_at)
            }
          />
        )}
      </section>

      <div className="overview-grid">
        <section className="surface activity-surface">
          <div className="surface-heading">
            <div>
              <h2>Ready for what you need?</h2>
              <p>Based on current measured quality</p>
            </div>
            <Activity size={17} />
          </div>
          <div className="activity-list">
            {activities.slice(0, 5).map((item) => (
              <div className="activity-row" key={item.activity}>
                <span>{activityNames[item.activity] ?? titleCase(item.activity)}</span>
                <div className="activity-track">
                  <i
                    style={{ width: `${item.score ?? 12}%` }}
                    className={`fit-${item.condition}`}
                  />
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
        <section className="surface diagnosis-summary">
          <div className="surface-heading">
            <div>
              <h2>What Zodyark sees</h2>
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
          <div className="surface-heading">
            <div>
              <h2>Next likely change</h2>
              <p>Internet Weather · local forecast</p>
            </div>
            <button className="section-link" onClick={() => onNavigate("weather")}>
              Open forecast <ChevronRight size={13} />
            </button>
          </div>
          {forecast.readiness === "learning" ? (
            <div className="learning-block">
              <div className="learning-orbit">
                <span />
              </div>
              <div>
                <strong>Learning this network</strong>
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
