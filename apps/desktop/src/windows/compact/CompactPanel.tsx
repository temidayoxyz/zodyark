import { getCurrentWindow } from "@tauri-apps/api/window";
import { useMutation } from "@tanstack/react-query";
import { ExternalLink, Pause, Play, RefreshCw, Settings } from "lucide-react";
import { useEffect } from "react";
import { Brand } from "../../components/Brand";
import { ConditionPill, MonitoringPill } from "../../components/ConditionPill";
import { desktop } from "../../lib/desktop";
import { clockTime, metric, relativeTime, titleCase } from "../../lib/format";
import type { BootstrapState } from "../../types-generated/contracts";

export function CompactPanel({ state, refresh }: { state: BootstrapState; refresh: () => void }) {
  const test = useMutation({ mutationFn: desktop.runTest, onSuccess: refresh });
  const toggle = useMutation({
    mutationFn: state.monitoring_status === "paused" ? desktop.resume : desktop.pause,
    onSuccess: refresh,
  });
  const upcoming = state.forecast.windows.find((item) => item.poor_connection_probability >= 0.45);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && "__TAURI_INTERNALS__" in window) void getCurrentWindow().hide();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  const openMain = async (page?: string) => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    const { WebviewWindow } = await import("@tauri-apps/api/webviewWindow");
    const main = await WebviewWindow.getByLabel("main");
    await main?.show();
    await main?.setFocus();
    if (page) window.dispatchEvent(new CustomEvent("compact:navigate", { detail: page }));
  };
  return (
    <main className="compact-panel">
      <header>
        <Brand />
        <MonitoringPill status={state.monitoring_status} />
      </header>
      <section className="compact-status">
        <div>
          <ConditionPill condition={state.snapshot.condition} />
          <span>{titleCase(state.snapshot.confidence)} confidence</span>
        </div>
        <strong className={`state-${state.snapshot.condition}`}>
          {state.snapshot.health_score === null ? "—" : Math.round(state.snapshot.health_score)}
          <small>/100</small>
        </strong>
        <h1>{state.diagnosis.title}</h1>
        <p>{state.diagnosis.explanation}</p>
      </section>
      <section className="compact-metrics" aria-label="Current measurements">
        <div>
          <span>Latency</span>
          <strong>{metric(state.snapshot.latency_ms, " ms")}</strong>
        </div>
        <div>
          <span>Jitter</span>
          <strong>{metric(state.snapshot.jitter_ms, " ms")}</strong>
        </div>
        <div>
          <span>Loss</span>
          <strong>{metric(state.snapshot.packet_loss_percent, "%", 1)}</strong>
        </div>
        <div>
          <span>DNS</span>
          <strong>{metric(state.snapshot.dns_latency_ms, " ms")}</strong>
        </div>
      </section>
      <section className="compact-fit">
        <div className="compact-section-title">
          <span>Activity fit</span>
          <small>Updated {relativeTime(state.snapshot.observed_at)}</small>
        </div>
        {state.activities.slice(0, 3).map((item) => (
          <div className="compact-fit-row" key={item.activity}>
            <span>{titleCase(item.activity)}</span>
            <strong className={`fit-${item.condition}`}>{titleCase(item.condition)}</strong>
          </div>
        ))}
      </section>
      <section className="compact-forecast">
        <span>Next likely change</span>
        {upcoming ? (
          <>
            <strong>
              {upcoming.label} around {clockTime(upcoming.starts_at)}
            </strong>
            <small>
              {Math.round(upcoming.poor_connection_probability * 100)}% risk ·{" "}
              {upcoming.comparable_period_count} comparable periods
            </small>
          </>
        ) : (
          <>
            <strong>Learning this network</strong>
            <small>{state.forecast.disclosure}</small>
          </>
        )}
      </section>
      {test.data && (
        <div className="compact-test-note">
          Test completed · {(test.data.bytes_transferred / 1024).toFixed(1)} KB transferred
        </div>
      )}
      <div className="compact-actions">
        <button className="button primary" onClick={() => test.mutate()} disabled={test.isPending}>
          <RefreshCw className={test.isPending ? "spin" : ""} size={14} />
          {test.isPending ? "Testing…" : "Run test"}
        </button>
        <button className="button" onClick={() => void openMain()}>
          <ExternalLink size={14} />
          Dashboard
        </button>
      </div>
      <footer>
        <button onClick={() => toggle.mutate()}>
          {state.monitoring_status === "paused" ? <Play size={13} /> : <Pause size={13} />}
          {state.monitoring_status === "paused" ? "Resume monitoring" : "Pause monitoring"}
        </button>
        <button onClick={() => void openMain("settings")}>
          <Settings size={13} />
          Settings
        </button>
      </footer>
    </main>
  );
}
