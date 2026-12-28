import { summarize } from "../../lib/analysis";
import { useQuery } from "@tanstack/react-query";
import { Table2 } from "lucide-react";
import uPlot from "uplot";
import { useEffect, useRef, useState } from "react";
import { InlineError } from "../../components/InlineError";
import { desktop } from "../../lib/desktop";
import { clockTime, metric, titleCase } from "../../lib/format";
import type { NetworkSnapshot } from "../../types-generated/contracts";

function TimelineChart({ points }: { points: NetworkSnapshot[] }) {
  const host = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!host.current || points.length < 2) return;
    const hostNode = host.current;
    const data: uPlot.AlignedData = [
      points.map((point) => new Date(point.observed_at).getTime() / 1000),
      points.map((point) => point.health_score),
      points.map((point) => point.latency_ms),
    ];
    const plot = new uPlot(
      {
        width: hostNode.clientWidth,
        height: 300,
        cursor: { drag: { x: true, y: false } },
        axes: [
          { stroke: "#8b918b", grid: { stroke: "#dde1da55" } },
          { scale: "score", stroke: "#8695a6", grid: { stroke: "#8695a633" } },
          { scale: "latency", side: 1, stroke: "#8695a6", grid: { show: false } },
        ],
        scales: { x: { time: true }, score: { range: [0, 100] }, latency: { auto: true } },
        series: [
          {},
          {
            label: "Health score",
            stroke: "#20ac90",
            width: 2,
            scale: "score",
            value: (_self, raw) => (raw === null ? "Not measured" : `${Math.round(raw)}/100`),
          },
          {
            label: "Latency",
            stroke: "#8793ec",
            width: 1.5,
            scale: "latency",
            value: (_self, raw) => (raw === null ? "Not measured" : `${Math.round(raw)} ms`),
          },
        ],
      },
      data,
      hostNode,
    );
    const resize = new ResizeObserver(([entry]) => {
      if (entry) plot.setSize({ width: Math.floor(entry.contentRect.width), height: 300 });
    });
    resize.observe(hostNode);
    return () => {
      resize.disconnect();
      plot.destroy();
    };
  }, [points]);
  return <div className="timeline-chart" ref={host} aria-label="Health score and latency chart" />;
}

export function TimelinePage() {
  const [hours, setHours] = useState(24);

  const history = useQuery({
    queryKey: ["history", hours],
    refetchInterval: 60000,
    queryFn: () => {
      const to = new Date();
      return desktop.history(
        new Date(to.getTime() - hours * 3600000).toISOString(),
        to.toISOString(),
        1800,
      );
    },
  });
  return (
    <div className="page timeline-page">
      <header className="page-header">
        <div>
          <h1 className="page-title">Timeline</h1>
          <p className="page-subtitle">
            Measured history from this computer, downsampled for the current view.
          </p>
        </div>
        <div className="segmented">
          {[1, 6, 24, 168, 720].map((value) => (
            <button
              className={hours === value ? "active" : ""}
              onClick={() => setHours(value)}
              key={value}
            >
              {value === 1
                ? "1 hour"
                : value === 6
                  ? "6 hours"
                  : value === 24
                    ? "24 hours"
                    : value === 168
                      ? "7 days"
                      : "30 days"}
            </button>
          ))}
        </div>
      </header>
      {history.isError && (
        <InlineError error={history.error} retry={() => void history.refetch()} />
      )}
      {history.isPending && <p role="status">Reading local history…</p>}
      {history.data && history.data.length > 0 && (
        <div className="summary-grid">
          {summarize(history.data).map(([label, value]) => (
            <div className="surface" key={label}>
              {label}
              <strong>{value}</strong>
            </div>
          ))}
        </div>
      )}
      <section className="surface timeline-surface">
        <div className="surface-heading">
          <div>
            <h2>Health and response time</h2>
            <p>Drag to zoom · double-click to reset · refreshes every minute</p>
          </div>
          <span className="legend">
            <i className="health" />
            Health score
            <i className="latency" />
            Latency
          </span>
        </div>
        {history.data && history.data.length >= 2 ? (
          <TimelineChart points={history.data} />
        ) : (
          <div className="chart-learning">
            <span />
            <strong>Building the timeline</strong>
            <p>At least two stored observations are needed to draw a connection trace.</p>
          </div>
        )}
      </section>
      <section className="surface accessible-table">
        <div className="surface-heading">
          <div>
            <h2>Accessible data table</h2>
            <p>Latest 100 sampled observations · local time</p>
          </div>
          <Table2 size={17} />
        </div>
        <div className="table-scroll">
          <table>
            <thead>
              <tr>
                <th>Time</th>
                <th>Condition</th>
                <th>Score</th>
                <th>Latency</th>
                <th>Jitter</th>
                <th>Loss</th>
                <th>DNS</th>
              </tr>
            </thead>
            <tbody>
              {history.data
                ?.slice(-100)
                .reverse()
                .map((point) => (
                  <tr key={point.observed_at}>
                    <td>
                      {new Date(point.observed_at).toLocaleDateString()}{" "}
                      {clockTime(point.observed_at)}
                    </td>
                    <td>
                      <span className={`table-state state-${point.condition}`} />
                      {titleCase(point.condition)}
                    </td>
                    <td>{metric(point.health_score, "/100")}</td>
                    <td>{metric(point.latency_ms, " ms")}</td>
                    <td>{metric(point.jitter_ms, " ms")}</td>
                    <td>{metric(point.packet_loss_percent, "%", 1)}</td>
                    <td>{metric(point.dns_latency_ms, " ms")}</td>
                  </tr>
                ))}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}
