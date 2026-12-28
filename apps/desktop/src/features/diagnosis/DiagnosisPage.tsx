import { DotMeter } from "../../components/DotMeter";
import {
  AlertTriangle,
  CheckCircle2,
  ChevronRight,
  CircleHelp,
  Lightbulb,
  Microscope,
} from "lucide-react";
import { confidenceLabel, metric, relativeTime, titleCase } from "../../lib/format";
import type { ActivitySuitability, Diagnosis } from "../../types-generated/contracts";

export function DiagnosisPage({
  diagnosis,
  activities,
}: {
  diagnosis: Diagnosis;
  activities: ActivitySuitability[];
}) {
  const impacted = activities.filter(
    (activity) => activity.condition === "poor" || activity.condition === "limited",
  );
  const healthy = diagnosis.diagnosis_type === "healthy";
  return (
    <div className="page diagnosis-page">
      <header className="page-header">
        <div>
          <h1 className="page-title">Diagnosis</h1>
          <p className="page-subtitle">
            Observations, interpretation, and safe actions are kept separate.
          </p>
        </div>
      </header>
      <section className="diagnosis-hero surface">
        <div className={`diagnosis-icon severity-${diagnosis.severity}`}>
          {healthy ? <CheckCircle2 size={26} /> : <AlertTriangle size={26} />}
        </div>
        <div className="finding-text">
          <span>
            {confidenceLabel(diagnosis.confidence)} · Updated {relativeTime(diagnosis.created_at)}
          </span>
          <h2>{diagnosis.title}</h2>
          <p>{diagnosis.explanation}</p>
        </div>
        <DotMeter score={diagnosis.confidence * 100} label="Confidence" unit="%" />
        <div className="impact-count">
          <strong>
            {impacted.length}
            <small> / {activities.length}</small>
          </strong>
          <span>Activities affected</span>
        </div>
      </section>
      <div className="diagnosis-grid">
        <section className="surface evidence-section">
          <div className="surface-heading">
            <div>
              <h2>Observation</h2>
              <p>What the probes measured</p>
            </div>
            <Microscope size={17} />
          </div>
          {diagnosis.evidence.length > 0 ? (
            <div className="evidence-list">
              {diagnosis.evidence.map((item, index) => (
                <div className="evidence-row" key={`${item.metric}-${index}`}>
                  <div>
                    <strong>{titleCase(item.metric)}</strong>
                    <span>{item.source.replaceAll("_", " ")}</span>
                  </div>
                  <em>
                    {typeof item.observed_value === "number"
                      ? metric(
                          item.observed_value,
                          item.metric.includes("percent")
                            ? "%"
                            : item.metric.includes("ms")
                              ? " ms"
                              : "",
                          1,
                        )
                      : String(item.observed_value)}
                  </em>
                  <small>
                    {item.threshold_or_baseline !== null
                      ? `${titleCase(item.comparison)} ${String(item.threshold_or_baseline)}`
                      : titleCase(item.comparison)}
                  </small>
                </div>
              ))}
            </div>
          ) : (
            <p className="section-copy">
              No measurement currently crosses a diagnostic threshold. Zodyark still preserves the
              underlying history.
            </p>
          )}
        </section>
        <section className="surface interpretation-section">
          <div className="surface-heading">
            <div>
              <h2>Interpretation</h2>
              <p>What the evidence suggests</p>
            </div>
            <CircleHelp size={17} />
          </div>
          <div className="interpretation-copy">
            <strong>Primary finding</strong>
            <p>{diagnosis.explanation}</p>
            {diagnosis.contributing_factors.length > 0 && (
              <>
                <strong>Contributing factors</strong>
                <ul>
                  {diagnosis.contributing_factors.map((factor) => (
                    <li key={factor}>
                      <ChevronRight size={13} />
                      {titleCase(factor)}
                    </li>
                  ))}
                </ul>
              </>
            )}
            <aside>
              <strong>What Zodyark cannot determine</strong>
              {diagnosis.limitation}
            </aside>
          </div>
        </section>
        <section className="surface recommendations-section">
          <div className="surface-heading">
            <div>
              <h2>Recommended actions</h2>
              <p>Low-risk steps supported by the evidence</p>
            </div>
            <Lightbulb size={17} />
          </div>
          {diagnosis.recommendations.length > 0 ? (
            <div className="recommendation-list">
              {diagnosis.recommendations.map((item, index) => (
                <article key={item.id}>
                  <span>{index + 1}</span>
                  <div>
                    <strong>{item.title}</strong>
                    <p>{item.description}</p>
                    <small>{titleCase(item.risk)} risk</small>
                  </div>
                </article>
              ))}
            </div>
          ) : (
            <p className="section-copy">
              No corrective action is needed for the current measurements. Keep monitoring to catch
              changes.
            </p>
          )}
        </section>
        <section className="surface impact-section">
          <div className="surface-heading">
            <div>
              <h2>Practical impact</h2>
              <p>Activities most affected now</p>
            </div>
          </div>
          {impacted.length ? (
            <div className="impact-list">
              {impacted.map((item) => (
                <div key={item.activity}>
                  <strong>{titleCase(item.activity)}</strong>
                  <span className={`fit-${item.condition}`}>{titleCase(item.condition)}</span>
                  <p>
                    {item.limiting_factors[0]?.explanation ??
                      "Current measurements reduce reliability."}
                  </p>
                </div>
              ))}
            </div>
          ) : (
            <p className="section-copy">No measured activity is currently poor or limited.</p>
          )}
        </section>
      </div>
    </div>
  );
}
