//! Deterministic, offline report rendering.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;
use zodyark_core::NetworkSnapshot;
use zodyark_diagnostics::Diagnosis;

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ReportOptions {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub network_name: String,
    pub redact_network_name: bool,
    pub include_technical_details: bool,
    pub include_router_metrics: bool,
    pub include_forecast_accuracy: bool,
    pub report_kind: ReportKind,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum ReportKind {
    Summary,
    ProviderComplaint,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ReportSummary {
    pub generated_at: DateTime<Utc>,
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub network: String,
    pub sample_count: u32,
    pub uptime_percent: Option<f64>,
    pub median_latency_ms: Option<f64>,
    pub p95_latency_ms: Option<f64>,
    pub median_jitter_ms: Option<f64>,
    pub average_packet_loss_percent: Option<f64>,
    pub outage_observations: u32,
    pub common_diagnoses: Vec<String>,
}

#[derive(Debug, Error)]
pub enum ReportError {
    #[error("CSV rendering failed: {0}")]
    Csv(#[from] csv::Error),
    #[error("report encoding failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("report output failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("report data could not be encoded as UTF-8")]
    Utf8,
}

fn percentile(mut values: Vec<f64>, ratio: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let index = (values.len() as f64 * ratio).ceil() as usize - 1;
    values.get(index).copied()
}

#[must_use]
pub fn summarize(
    options: &ReportOptions,
    snapshots: &[NetworkSnapshot],
    diagnoses: &[Diagnosis],
) -> ReportSummary {
    let relevant = snapshots
        .iter()
        .filter(|item| item.observed_at >= options.from && item.observed_at <= options.to)
        .collect::<Vec<_>>();
    let online_count = relevant.iter().filter(|item| item.online).count();
    let uptime =
        (!relevant.is_empty()).then_some(online_count as f64 / relevant.len() as f64 * 100.0);
    let latency = relevant
        .iter()
        .filter_map(|item| item.latency_ms)
        .collect::<Vec<_>>();
    let jitter = relevant
        .iter()
        .filter_map(|item| item.jitter_ms)
        .collect::<Vec<_>>();
    let losses = relevant
        .iter()
        .filter_map(|item| item.packet_loss_percent)
        .collect::<Vec<_>>();
    let mut counts = std::collections::BTreeMap::new();
    for diagnosis in diagnoses
        .iter()
        .filter(|item| item.created_at >= options.from && item.created_at <= options.to)
    {
        let label = format!("{:?}", diagnosis.diagnosis_type);
        *counts.entry(label).or_insert(0u32) += 1;
    }
    let mut common = counts.into_iter().collect::<Vec<_>>();
    common.sort_by_key(|item| std::cmp::Reverse(item.1));
    ReportSummary {
        generated_at: Utc::now(),
        from: options.from,
        to: options.to,
        network: if options.redact_network_name {
            "Redacted network".into()
        } else {
            options.network_name.clone()
        },
        sample_count: u32::try_from(relevant.len()).unwrap_or(u32::MAX),
        uptime_percent: uptime,
        median_latency_ms: percentile(latency.clone(), 0.5),
        p95_latency_ms: if latency.len() >= 20 {
            percentile(latency, 0.95)
        } else {
            None
        },
        median_jitter_ms: percentile(jitter, 0.5),
        average_packet_loss_percent: (!losses.is_empty())
            .then(|| losses.iter().sum::<f64>() / losses.len() as f64),
        outage_observations: u32::try_from(relevant.iter().filter(|item| !item.online).count())
            .unwrap_or(u32::MAX),
        common_diagnoses: common
            .into_iter()
            .take(5)
            .map(|(label, count)| format!("{label} ({count})"))
            .collect(),
    }
}

pub fn render_json(summary: &ReportSummary) -> Result<String, ReportError> {
    Ok(serde_json::to_string_pretty(summary)?)
}

pub fn render_csv(snapshots: &[NetworkSnapshot]) -> Result<String, ReportError> {
    let mut writer = csv::Writer::from_writer(Vec::new());
    writer.write_record([
        "observed_at",
        "condition",
        "online",
        "health_score",
        "latency_ms",
        "jitter_ms",
        "packet_loss_percent",
        "dns_latency_ms",
        "http_latency_ms",
    ])?;
    for item in snapshots {
        writer.write_record([
            item.observed_at.to_rfc3339(),
            format!("{:?}", item.condition),
            item.online.to_string(),
            item.health_score
                .map(|value| format!("{value:.2}"))
                .unwrap_or_default(),
            item.latency_ms
                .map(|value| format!("{value:.2}"))
                .unwrap_or_default(),
            item.jitter_ms
                .map(|value| format!("{value:.2}"))
                .unwrap_or_default(),
            item.packet_loss_percent
                .map(|value| format!("{value:.2}"))
                .unwrap_or_default(),
            item.dns_latency_ms
                .map(|value| format!("{value:.2}"))
                .unwrap_or_default(),
            item.http_latency_ms
                .map(|value| format!("{value:.2}"))
                .unwrap_or_default(),
        ])?;
    }
    String::from_utf8(
        writer
            .into_inner()
            .map_err(csv::IntoInnerError::into_error)?,
    )
    .map_err(|_| ReportError::Utf8)
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn display(value: Option<f64>, suffix: &str) -> String {
    value.map_or_else(
        || "Not measured".into(),
        |value| format!("{value:.1}{suffix}"),
    )
}

#[must_use]
pub fn render_html(summary: &ReportSummary, kind: ReportKind) -> String {
    let title = match kind {
        ReportKind::Summary => "Internet health summary",
        ReportKind::ProviderComplaint => "Connection evidence report",
    };
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>{title}</title><style>
@page{{size:auto;margin:16mm}}body{{font-family:system-ui,-apple-system,sans-serif;color:#171917;max-width:880px;margin:auto;line-height:1.45}}header{{border-bottom:3px solid #171917;padding-bottom:1rem}}h1{{font-size:28px}}.grid{{display:grid;grid-template-columns:repeat(3,1fr);gap:12px;margin:24px 0}}.metric{{border:1px solid #DDE1DA;border-radius:10px;padding:14px}}.label{{color:#686D68;font-size:12px}}.value{{font-size:22px;font-variant-numeric:tabular-nums}}footer{{margin-top:36px;color:#686D68;font-size:12px}}@media print{{body{{max-width:none}}}}
</style></head><body><header><div class="label">Zodyark · deterministic local report</div><h1>{title}</h1><p>{network}<br>{from} to {to}</p></header><main><h2>Observed summary</h2><div class="grid"><div class="metric"><div class="label">Online observations</div><div class="value">{uptime}</div></div><div class="metric"><div class="label">Median latency</div><div class="value">{latency}</div></div><div class="metric"><div class="label">p95 latency</div><div class="value">{p95}</div></div><div class="metric"><div class="label">Median jitter</div><div class="value">{jitter}</div></div><div class="metric"><div class="label">Average loss</div><div class="value">{loss}</div></div><div class="metric"><div class="label">Offline observations</div><div class="value">{outages}</div></div></div><h2>Scope and limitations</h2><p>This report records end-device probes. It can show timing and repetition, but cannot prove the exact location of every upstream fault or inspect encrypted traffic.</p></main><footer>Generated {generated}. No remote assets, browsing history, packet contents, or credentials are included.</footer></body></html>"#,
        network = escape(&summary.network),
        from = summary.from.to_rfc3339(),
        to = summary.to.to_rfc3339(),
        uptime = display(summary.uptime_percent, "%"),
        latency = display(summary.median_latency_ms, " ms"),
        p95 = display(summary.p95_latency_ms, " ms"),
        jitter = display(summary.median_jitter_ms, " ms"),
        loss = display(summary.average_packet_loss_percent, "%"),
        outages = summary.outage_observations,
        generated = summary.generated_at.to_rfc3339()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_escapes_network_names() {
        let now = Utc::now();
        let summary = ReportSummary {
            generated_at: now,
            from: now,
            to: now,
            network: "<script>alert(1)</script>".into(),
            sample_count: 0,
            uptime_percent: None,
            median_latency_ms: None,
            p95_latency_ms: None,
            median_jitter_ms: None,
            average_packet_loss_percent: None,
            outage_observations: 0,
            common_diagnoses: vec![],
        };
        let html = render_html(&summary, ReportKind::Summary);
        assert!(!html.contains("<script>alert"));
        assert!(html.contains("&lt;script&gt;"));
    }
}
