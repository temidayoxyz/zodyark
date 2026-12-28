import { useState } from "react";
import { ArrowUpRight, Timer, AudioLines, Unplug, Globe2 } from "lucide-react";
import type { NetworkSnapshot } from "../../types-generated/contracts";
import { clockTime, titleCase } from "../../lib/format";

const metrics = [
  ["latency_ms", "Latency", Timer, "Round-trip time for a small request"],
  ["jitter_ms", "Jitter", AudioLines, "Variation in response time"],
  ["packet_loss_percent", "Probe loss", Unplug, "Share of checks that did not complete"],
  ["dns_latency_ms", "DNS", Globe2, "Time to resolve a configured test name"],
  ["health_score", "Health", Timer, "Connection score out of 100"],
] as const;

export function Performance({
  snapshot,
  history,
  diagnose,
}: {
  snapshot: NetworkSnapshot;
  history: NetworkSnapshot[];
  diagnose: () => void;
}) {
  const [selected, select] = useState(0);
  const [hover, setHover] = useState<number>();
  const [key, label] = metrics[selected] ?? metrics[0];
  const end = Date.parse(snapshot.observed_at);
  const start = end - 1800000;
  const bins = Array.from({ length: 45 }, () => ({ sum: 0, count: 0 }));
  for (const point of history) {
    const value = point[key],
      time = Date.parse(point.observed_at);
    if (value === null || time < start || time > end) continue;
    const bin = bins[Math.min(44, Math.floor((time - start) / 40000))];
    if (bin) {
      bin.sum += value;
      bin.count++;
    }
  }
  const values = bins.map((b) => (b.count ? b.sum / b.count : null));
  const peak = Math.max(...values.map((v) => v ?? 0));
  const scale = selected === 4 ? 100 : Math.ceil(peak / 4 || 1) * 4;
  const unit = selected === 4 ? "" : selected === 2 ? "%" : " ms";
  const score = snapshot.health_score;
  return (
    <>
      <section className="readings" aria-label="Choose a chart metric">
        {metrics.slice(0, 4).map(([field, name, Icon, hint], index) => {
          const samples = history.flatMap((p) => (p[field] === null ? [] : [p[field]])).slice(-14);
          const max = Math.max(...samples, 0.01);
          return (
            <button
              className="reading surface"
              key={field}
              title={hint}
              aria-pressed={selected === index}
              onClick={() => select(index)}
            >
              <span>
                <Icon size={16} />
                {name}
              </span>
              <div>
                <b>
                  {snapshot[field]?.toFixed(index === 2 ? 1 : 0) ?? "—"}
                  <small>{index === 2 ? "%" : " ms"}</small>
                </b>
                {samples.length > 1 && (
                  <svg aria-hidden="true" viewBox="0 0 70 34">
                    {samples.map((v, i) => (
                      <rect
                        key={i}
                        x={i * 5}
                        y={33 - (32 * v) / max}
                        width="3"
                        height={Math.max(1, (32 * v) / max)}
                        rx="1.5"
                        opacity={0.35 + (v / max) * 0.65}
                      />
                    ))}
                  </svg>
                )}
              </div>
            </button>
          );
        })}
      </section>
      <div className="insights">
        <section className="surface plot">
          <div className="plot-heading">
            <h2>Network performance</h2>
            <select
              aria-label="Chart metric"
              value={selected}
              onChange={(e) => select(Number(e.target.value))}
            >
              {metrics.map(([, name], i) => (
                <option key={name} value={i}>
                  {name}
                </option>
              ))}
            </select>
          </div>
          <p>{label} · 40s averages over 30 minutes</p>
          <div
            className="bars"
            role="img"
            aria-label={
              label +
              " peak interval average " +
              (values.some((v) => v !== null) ? peak.toFixed(1) + unit : "unavailable")
            }
            tabIndex={0}
            onBlur={() => setHover(undefined)}
            onMouseLeave={() => setHover(undefined)}
            onKeyDown={(e) => {
              if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
                e.preventDefault();
                setHover(
                  Math.max(0, Math.min(44, (hover ?? 44) + (e.key === "ArrowLeft" ? -1 : 1))),
                );
              }
            }}
          >
            {[0, 1, 2, 3, 4].map((n) => (
              <div key={n} className="grid-line" style={{ bottom: n * 25 + "%" }}>
                <span>
                  {(scale * n) / 4}
                  {unit}
                </span>
              </div>
            ))}
            {values.map((v, i) => (
              <div key={i} onMouseEnter={() => setHover(i)} className="bin">
                {v !== null && <i style={{ height: (v / scale) * 100 + "%" }} />}
              </div>
            ))}
            {values.every((v) => v === null) && (
              <span className="no-bars">Waiting for {label.toLowerCase()} samples</span>
            )}
            {hover !== undefined && (
              <output
                style={{ left: Math.max(12, Math.min(88, (100 * (hover + 0.5)) / 45)) + "%" }}
              >
                {clockTime(new Date(start + hover * 40000).toISOString())} ·{" "}
                {values[hover] == null ? "No data" : values[hover].toFixed(1) + unit}
              </output>
            )}
          </div>
          <div className="times">
            {[0, 1, 2, 3, 4, 5].map((i) => (
              <span key={i}>{clockTime(new Date(start + i * 360000).toISOString())}</span>
            ))}
          </div>
        </section>
        <section className="dial surface">
          <div className="plot-heading">
            <h2>Network health</h2>
            <button aria-label="Open diagnosis" onClick={diagnose}>
              <ArrowUpRight size={17} />
            </button>
          </div>
          <div className="meter">
            <svg viewBox="0 0 240 126" aria-hidden="true">
              {Array.from({ length: 61 }, (_, i) => (
                <g
                  key={i}
                  transform={`rotate(${i * 3} 120 120)`}
                  fill={score !== null && score > 0 && i <= score * 0.6 ? "#c2ff90" : "#ffffff36"}
                >
                  {[7, 14, 21, 28].map((x) => (
                    <circle key={x} cx={x} cy="120" r="2.05" />
                  ))}
                </g>
              ))}
            </svg>
            <b>
              {score === null ? "—" : Math.round(score)}
              <small>/100</small>
            </b>
            <span>{titleCase(snapshot.condition)}</span>
          </div>
          <p>
            {titleCase(snapshot.confidence)} confidence ·{" "}
            {snapshot.sample_quality.independent_targets} targets
          </p>
        </section>
      </div>
    </>
  );
}
