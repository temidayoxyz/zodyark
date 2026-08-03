import { CalendarClock, Clock3, ShieldCheck, Sparkles, TrendingUp } from "lucide-react";
import { clockTime, confidenceLabel, metric, titleCase } from "../../lib/format";
import type { Forecast } from "../../types-generated/contracts";

export function WeatherPage({ forecast }: { forecast: Forecast }) {
  const windows = forecast.windows.slice(0, 12);
  const riskWindow = windows.reduce<(typeof windows)[number] | null>(
    (worst, item) =>
      !worst || item.poor_connection_probability > worst.poor_connection_probability ? item : worst,
    null,
  );
  const readinessCopy = {
    learning: "Less than 24 hours of relevant history",
    early_forecast: "Time-of-day trends with cautious confidence",
    pattern_forecast: "Weekday and recurring patterns are available",
    established_forecast: "At least 14 relevant days support this network",
  }[forecast.readiness];
  return (
    <div className="page weather-page">
      <header className="page-header">
        <div>
          <h1 className="page-title">Internet Weather</h1>
          <p className="page-subtitle">
            A local statistical forecast of this network—not weather data and never a certainty.
          </p>
        </div>
        <div className="readiness-chip">
          <Sparkles size={14} />
          <span>{titleCase(forecast.readiness)}</span>
          <small>{forecast.relevant_days} relevant days</small>
        </div>
      </header>
      <section className="weather-hero surface">
        <div>
          <span className="eyebrow">Next three hours</span>
          <h2>{riskWindow?.label ?? "Learning this network"}</h2>
          <p>{forecast.disclosure}</p>
        </div>
        <div className="weather-stat">
          <strong>
            {riskWindow ? `${Math.round(riskWindow.poor_connection_probability * 100)}%` : "—"}
          </strong>
          <span>Peak poor-connection risk</span>
          <small>
            {riskWindow
              ? `${confidenceLabel(riskWindow.confidence)} · ${riskWindow.comparable_period_count} comparable periods`
              : readinessCopy}
          </small>
        </div>
      </section>
      <section className="surface weather-timeline-section">
        <div className="surface-heading">
          <div>
            <h2>Connection outlook</h2>
            <p>30-minute windows · Current time marked at the left edge</p>
          </div>
          <div className="segmented">
            <button className="active">Next 3 hours</button>
            <button>Rest of today</button>
            <button disabled={forecast.readiness !== "established_forecast"}>Tomorrow</button>
          </div>
        </div>
        <div className="forecast-timeline" aria-label="Forecast timeline">
          {windows.map((window, index) => (
            <article
              className={`forecast-window state-${window.expected_condition} ${index === 0 ? "current" : ""}`}
              key={window.starts_at}
            >
              <time>{clockTime(window.starts_at)}</time>
              <div className="weather-glyph">
                <span />
                <i style={{ width: `${Math.max(7, window.poor_connection_probability * 100)}%` }} />
              </div>
              <strong>{window.label}</strong>
              <span>{Math.round(window.poor_connection_probability * 100)}% risk</span>
              <small>
                {window.expected_ranges.score.low === null
                  ? "Range learning"
                  : `${Math.round(window.expected_ranges.score.low)}–${Math.round(window.expected_ranges.score.high ?? window.expected_ranges.score.low)}/100`}
              </small>
            </article>
          ))}
        </div>
      </section>
      <div className="weather-grid">
        <section className="surface best-window">
          <div className="surface-heading">
            <div>
              <h2>Best likely window</h2>
              <p>Highest expected score in view</p>
            </div>
            <ShieldCheck size={17} />
          </div>
          <div className="weather-detail">
            {forecast.best_window_start ? (
              <>
                <Clock3 size={29} />
                <div>
                  <strong>Starting around {clockTime(forecast.best_window_start)}</strong>
                  <p>Choose this period for a meeting or larger task when your schedule allows.</p>
                </div>
              </>
            ) : (
              <>
                <CalendarClock size={29} />
                <div>
                  <strong>Insufficient history</strong>
                  <p>Zodyark will identify a likely window after comparable periods exist.</p>
                </div>
              </>
            )}
          </div>
        </section>
        <section className="surface expected-range">
          <div className="surface-heading">
            <div>
              <h2>What may change</h2>
              <p>Expected measured ranges</p>
            </div>
            <TrendingUp size={17} />
          </div>
          {riskWindow ? (
            <div className="range-list">
              <div>
                <span>Health score</span>
                <strong>
                  {metric(riskWindow.expected_ranges.score.low, "")} –{" "}
                  {metric(riskWindow.expected_ranges.score.high, "")}
                </strong>
              </div>
              <div>
                <span>Latency</span>
                <strong>
                  {metric(riskWindow.expected_ranges.latency_ms.low, " ms")} –{" "}
                  {metric(riskWindow.expected_ranges.latency_ms.high, " ms")}
                </strong>
              </div>
              <div>
                <span>Packet loss</span>
                <strong>
                  {metric(riskWindow.expected_ranges.packet_loss_percent.low, "%", 1)} –{" "}
                  {metric(riskWindow.expected_ranges.packet_loss_percent.high, "%", 1)}
                </strong>
              </div>
            </div>
          ) : null}
        </section>
      </div>
      <aside className="forecast-disclosure">
        <strong>How to read this</strong>
        <p>
          Forecast probability comes from recurring windows on this network plus recent conditions.
          Unexpected provider or hardware failures cannot be predicted with certainty. Confidence
          falls with distance.
        </p>
      </aside>
    </div>
  );
}
