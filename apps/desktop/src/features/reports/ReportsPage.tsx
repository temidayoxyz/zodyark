import { save } from "@tauri-apps/plugin-dialog";
import { useMutation } from "@tanstack/react-query";
import { Braces, FileSpreadsheet, FileText, Lock, Printer, ShieldCheck } from "lucide-react";
import { useState } from "react";
import { InlineError } from "../../components/InlineError";
import { desktop } from "../../lib/desktop";

type Format = "csv" | "json" | "html";

export function ReportsPage() {
  const [range, setRange] = useState(7);
  const [kind, setKind] = useState<"summary" | "provider_complaint">("summary");
  const [technical, setTechnical] = useState(true);
  const [redact, setRedact] = useState(false);
  const [lastPath, setLastPath] = useState<string | null>(null);
  const exportMutation = useMutation({
    mutationFn: async (format: Format) => {
      const extension = format;
      const path = await save({
        title: "Save Zodyark report",
        defaultPath: `zodyark-${kind}.${extension}`,
        filters: [{ name: format.toUpperCase(), extensions: [extension] }],
      });
      if (!path) return null;
      const to = new Date();
      const from = new Date(to.getTime() - range * 86_400_000);
      return desktop.exportReport({
        path,
        format,
        options: {
          from: from.toISOString(),
          to: to.toISOString(),
          network_name: "Current network",
          redact_network_name: redact,
          include_technical_details: technical,
          include_router_metrics: false,
          include_forecast_accuracy: technical,
          report_kind: kind,
        },
      });
    },
    onSuccess: (path) => path && setLastPath(path),
  });
  return (
    <div className="page reports-page">
      <header className="page-header">
        <div>
          <h1 className="page-title">Reports</h1>
          <p className="page-subtitle">
            Export factual local evidence without an account, cloud service, or AI.
          </p>
        </div>
      </header>
      {exportMutation.isError && <InlineError error={exportMutation.error} />}
      {lastPath && (
        <div className="export-success" role="status">
          <ShieldCheck size={17} />
          <div>
            <strong>Report saved</strong>
            <span>{lastPath}</span>
          </div>
        </div>
      )}
      <div className="reports-layout">
        <section className="surface report-builder">
          <div className="surface-heading">
            <div>
              <h2>Build a report</h2>
              <p>Choose scope and privacy options</p>
            </div>
          </div>
          <div className="report-form">
            <fieldset>
              <legend>Report purpose</legend>
              <label className={kind === "summary" ? "selected" : ""}>
                <input
                  type="radio"
                  checked={kind === "summary"}
                  onChange={() => setKind("summary")}
                />
                <FileText size={18} />
                <span>
                  <strong>Internet health summary</strong>
                  <small>Uptime, quality, recurring diagnoses, and practical impact.</small>
                </span>
              </label>
              <label className={kind === "provider_complaint" ? "selected" : ""}>
                <input
                  type="radio"
                  checked={kind === "provider_complaint"}
                  onChange={() => setKind("provider_complaint")}
                />
                <Printer size={18} />
                <span>
                  <strong>Connection evidence for support</strong>
                  <small>
                    Plain factual periods and measurements without unsupported accusations.
                  </small>
                </span>
              </label>
            </fieldset>
            <div className="form-grid two">
              <label className="field">
                <span>Date range</span>
                <select
                  className="select"
                  value={range}
                  onChange={(event) => setRange(Number(event.target.value))}
                >
                  <option value={1}>Last 24 hours</option>
                  <option value={7}>Last 7 days</option>
                  <option value={30}>Last 30 days</option>
                  <option value={90}>Last 90 days</option>
                </select>
              </label>
              <label className="field">
                <span>Network</span>
                <select className="select">
                  <option>Current network</option>
                </select>
              </label>
            </div>
            <div className="report-checks">
              <label>
                <input
                  type="checkbox"
                  checked={technical}
                  onChange={(event) => setTechnical(event.target.checked)}
                />
                <span>
                  <strong>Include technical details</strong>
                  <small>
                    Add p95 latency, probe methods, and forecast accuracy when available.
                  </small>
                </span>
              </label>
              <label>
                <input
                  type="checkbox"
                  checked={redact}
                  onChange={(event) => setRedact(event.target.checked)}
                />
                <span>
                  <strong>Redact network name</strong>
                  <small>Replace the local profile label with “Redacted network.”</small>
                </span>
              </label>
            </div>
          </div>
        </section>
        <aside className="surface report-preview">
          <div className="preview-paper">
            <div className="preview-brand">Zodyark</div>
            <span>Deterministic local report</span>
            <h2>{kind === "summary" ? "Internet health summary" : "Connection evidence report"}</h2>
            <p>
              Current network · Last {range} {range === 1 ? "day" : "days"}
            </p>
            <div className="preview-rule" />
            <div className="preview-metrics">
              <i />
              <i />
              <i />
            </div>
            <div className="preview-lines">
              <i />
              <i />
              <i />
              <i />
            </div>
          </div>
          <div className="preview-note">
            <Lock size={14} />
            No remote assets, secrets, browsing history, or packet contents are included.
          </div>
        </aside>
      </div>
      <section className="surface export-options">
        <div>
          <h2>Export format</h2>
          <p>Every format is generated locally. HTML is self-contained and prints cleanly.</p>
        </div>
        <button
          className="export-button"
          onClick={() => exportMutation.mutate("csv")}
          disabled={exportMutation.isPending}
        >
          <FileSpreadsheet size={20} />
          <span>
            <strong>CSV</strong>
            <small>Measurement rows</small>
          </span>
        </button>
        <button
          className="export-button"
          onClick={() => exportMutation.mutate("json")}
          disabled={exportMutation.isPending}
        >
          <Braces size={20} />
          <span>
            <strong>JSON</strong>
            <small>Structured summary</small>
          </span>
        </button>
        <button
          className="export-button primary"
          onClick={() => exportMutation.mutate("html")}
          disabled={exportMutation.isPending}
        >
          <FileText size={20} />
          <span>
            <strong>Print-ready HTML</strong>
            <small>Offline document</small>
          </span>
        </button>
      </section>
    </div>
  );
}
