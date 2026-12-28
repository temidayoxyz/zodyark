import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Gauge, Globe2, Laptop, Table2 } from "lucide-react";
import type { LucideIcon } from "lucide-react";
import uPlot from "uplot";
import { useEffect, useRef, useState } from "react";
import { InlineError } from "../../components/InlineError";
import { desktop } from "../../lib/desktop";
import { bytes, titleCase } from "../../lib/format";
import type { UsagePeriod, UsageReport, UsageSourceKind } from "../../types-generated/contracts";

const PERIODS: { id: UsagePeriod; label: string }[] = [
  { id: "daily", label: "Daily" },
  { id: "weekly", label: "Weekly" },
  { id: "monthly", label: "Monthly" },
  { id: "yearly", label: "Yearly" },
];

const DOWNLOAD_COLOR = "#71c96b";
const UPLOAD_COLOR = "#bd8120";

function rangeFor(period: UsagePeriod): { from: Date; to: Date } {
  const to = new Date();
  const from = new Date(to);
  switch (period) {
    case "daily":
      from.setDate(from.getDate() - 13);
      break;
    case "weekly":
      from.setDate(from.getDate() - 7 * 12);
      break;
    case "monthly":
      from.setMonth(from.getMonth() - 12);
      break;
    case "yearly":
      from.setFullYear(from.getFullYear() - 5);
      break;
  }
  return { from, to };
}

function bucketLabel(iso: string, period: UsagePeriod): string {
  const date = new Date(iso);
  const options: Intl.DateTimeFormatOptions =
    period === "yearly"
      ? { year: "numeric" }
      : period === "monthly"
        ? { month: "short", year: "numeric" }
        : { month: "short", day: "numeric" };
  const formatted = new Intl.DateTimeFormat(undefined, options).format(date);
  return period === "weekly" ? `Week of ${formatted}` : formatted;
}

function sourceLabel(kind: UsageSourceKind, id: string): string {
  switch (kind) {
    case "local_interface":
      return id;
    case "router_wan":
      return "Whole household · router uplink";
    case "router_device":
      return titleCase(id);
  }
}

function UsageChart({ report }: { report: UsageReport }) {
  const host = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!host.current || report.buckets.length < 2) return;
    const hostNode = host.current;
    const data: uPlot.AlignedData = [
      report.buckets.map((bucket) => new Date(bucket.start).getTime() / 1000),
      report.buckets.map((bucket) => bucket.rx_bytes),
      report.buckets.map((bucket) => bucket.tx_bytes),
    ];
    const plot = new uPlot(
      {
        width: hostNode.clientWidth,
        height: 300,
        cursor: { drag: { x: true, y: false } },
        axes: [
          { stroke: "#8b918b", grid: { stroke: "#dde1da55" } },
          {
            stroke: "#8b918b",
            grid: { stroke: "#dde1da55" },
            size: 74,
            values: (_self, ticks) => ticks.map((tick) => bytes(tick)),
          },
        ],
        scales: { x: { time: true }, y: { auto: true } },
        series: [
          {},
          {
            label: "Download",
            stroke: DOWNLOAD_COLOR,
            width: 2,
            fill: `${DOWNLOAD_COLOR}22`,
            value: (_self, raw) => bytes(raw ?? null),
          },
          {
            label: "Upload",
            stroke: UPLOAD_COLOR,
            width: 1.5,
            fill: `${UPLOAD_COLOR}18`,
            value: (_self, raw) => bytes(raw ?? null),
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
  }, [report]);
  return <div className="timeline-chart" ref={host} aria-label="Data usage chart" />;
}

function QuotaCard({ quota }: { quota: NonNullable<UsageReport["quota"]> }) {
  const ratio = quota.cap_bytes > 0 ? Math.min(quota.used_bytes / quota.cap_bytes, 1) : 0;
  const percent = Math.round(ratio * 100);
  return (
    <section className="surface quota-surface" aria-label="Monthly data cap">
      <div className="surface-heading">
        <div>
          <h2>Monthly data cap</h2>
          <p>
            {quota.basis === "router_wan"
              ? "Counted from the router uplink, so every device on the network is included."
              : "Router uplink is not measured yet, so this counts this computer only."}
          </p>
        </div>
        <strong className="quota-percent">{percent}%</strong>
      </div>
      <div
        className="quota-meter"
        role="progressbar"
        aria-valuenow={percent}
        aria-valuemin={0}
        aria-valuemax={100}
      >
        <span
          className={`quota-fill ${ratio > 0.9 ? "near-limit" : ""}`}
          style={{ width: `${ratio * 100}%` }}
        />
      </div>
      <p className="quota-copy">
        {bytes(quota.used_bytes)} of {bytes(quota.cap_bytes)} used since{" "}
        {new Intl.DateTimeFormat(undefined, { month: "long", day: "numeric" }).format(
          new Date(quota.period_start),
        )}
        .
      </p>
    </section>
  );
}

function SourceIcon({ kind }: { kind: UsageSourceKind }) {
  const Icon: LucideIcon = kind === "router_wan" || kind === "router_device" ? Globe2 : Laptop;
  return <Icon aria-hidden="true" size={15} />;
}

export function UsagePage() {
  const [period, setPeriod] = useState<UsagePeriod>("daily");
  const client = useQueryClient();
  const { from, to } = rangeFor(period);
  const usage = useQuery({
    queryKey: ["usage", period],
    queryFn: () => desktop.usage(period, from.toISOString(), to.toISOString()),
  });
  useEffect(() => {
    let unsubscribe: () => void = () => undefined;
    void desktop
      .onUsage(() => {
        void client.invalidateQueries({ queryKey: ["usage"] });
      })
      .then((stop) => {
        unsubscribe = stop;
      });
    return () => unsubscribe();
  }, [client]);
  const report = usage.data;

  return (
    <div className="page usage-page">
      <header className="page-header">
        <div>
          <h1 className="page-title">Data usage</h1>
          <p className="page-subtitle">
            Bytes transferred while Zodyark runs. Gaps stay unmeasured instead of showing zero.
          </p>
        </div>
        <div className="segmented">
          {PERIODS.map(({ id, label }) => (
            <button
              className={period === id ? "active" : ""}
              onClick={() => setPeriod(id)}
              key={id}
            >
              {label}
            </button>
          ))}
        </div>
      </header>
      {usage.isError && <InlineError error={usage.error} retry={() => void usage.refetch()} />}
      {navigator.platform.startsWith("Linux") && <ProcessRates />}
      {report?.quota && <QuotaCard quota={report.quota} />}
      <section className="surface">
        <div className="surface-heading">
          <div>
            <h2>{titleCase(period)} transfer volume</h2>
            <p>Download and upload across all measured sources</p>
          </div>
          <span className="legend">
            <i className="download" />
            Download
            <i className="upload" />
            Upload
          </span>
        </div>
        {report && report.sources.length > 0 && report.buckets.length >= 2 ? (
          <UsageChart report={report} />
        ) : (
          <div className="chart-learning">
            <Gauge aria-hidden="true" size={20} />
            <strong>Building usage history</strong>
            <p>
              Byte counting starts as soon as monitoring runs and needs at least two measured
              periods to draw a trend.
            </p>
          </div>
        )}
      </section>
      <section className="surface">
        <div className="surface-heading">
          <div>
            <h2>Where the bytes went</h2>
            <p>Totals for the selected range, per measurement source</p>
          </div>
        </div>
        {report && report.sources.length > 0 ? (
          <ul className="source-list">
            {report.sources.map((source) => (
              <li className="source-row" key={`${source.kind}:${source.source_id}`}>
                <span className="source-name">
                  <SourceIcon kind={source.kind} />
                  {sourceLabel(source.kind, source.source_id)}
                </span>
                <span>{bytes(source.rx_bytes)} down</span>
                <span>{bytes(source.tx_bytes)} up</span>
                <span className="source-total">
                  {bytes(source.rx_bytes + source.tx_bytes)} total
                </span>
              </li>
            ))}
          </ul>
        ) : null}
        {report && !report.sources.some((source) => source.kind === "router_wan") && (
          <div className="hardware-notice">
            <Globe2 aria-hidden="true" size={15} />
            <span>
              Phones and other devices are only visible from the router. Turn on “Measure
              whole-network usage” in Settings to poll an UPnP gateway; until then this page counts
              this computer alone.
            </span>
          </div>
        )}
      </section>
      <section className="surface accessible-table">
        <div className="surface-heading">
          <div>
            <h2>Accessible data table</h2>
            <p>The same evidence without a chart</p>
          </div>
          <Table2 size={17} />
        </div>
        <div className="table-scroll">
          <table>
            <thead>
              <tr>
                <th>Period</th>
                <th>Download</th>
                <th>Upload</th>
                <th>Total</th>
                <th>Measured</th>
              </tr>
            </thead>
            <tbody>
              {[...(report?.buckets ?? [])].reverse().map((bucket) => (
                <tr key={bucket.start}>
                  <td>{bucketLabel(bucket.start, period)}</td>
                  <td>{bytes(bucket.rx_bytes)}</td>
                  <td>{bytes(bucket.tx_bytes)}</td>
                  <td>{bytes(bucket.rx_bytes + bucket.tx_bytes)}</td>
                  <td>
                    {bucket.covered_hours === 0
                      ? "No samples"
                      : `${bucket.covered_hours} of ${bucket.expected_hours} h`}
                  </td>
                </tr>
              ))}
              {(report?.buckets.length ?? 0) === 0 && (
                <tr>
                  <td colSpan={5}>No usage recorded in this range yet.</td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}

function ProcessRates() {
  const sample = useMutation({ mutationFn: desktop.sampleProcessRates, gcTime: 0 });
  return (
    <section className="surface accessible-table">
      <div className="surface-heading">
        <div>
          <h2>TCP traffic by process</h2>
          <p>
            One local snapshot over two seconds. Only established sockets with one visible owner are
            included. UDP, short connections and inaccessible processes are omitted. No history is
            saved.
          </p>
        </div>
        <button className="button" disabled={sample.isPending} onClick={() => sample.mutate()}>
          {sample.isPending ? "Sampling…" : "Sample now"}
        </button>
      </div>
      {sample.isError && (
        <InlineError
          error={sample.error instanceof Error ? sample.error : new Error(String(sample.error))}
          retry={() => sample.mutate()}
        />
      )}
      {sample.data &&
        (!sample.data.length ? (
          <p role="status" className="surface-note">
            No comparable TCP counters. Check for an active transfer and kernel counter support.
          </p>
        ) : (
          <div className="table-scroll">
            <table>
              <caption>
                Up to 25 visible processes · {new Date(sample.submittedAt).toLocaleTimeString()}
              </caption>
              <thead>
                <tr>
                  <th>Process</th>
                  <th>PID</th>
                  <th>Received</th>
                  <th>Sent</th>
                </tr>
              </thead>
              <tbody>
                {sample.data.map((row) => (
                  <tr key={row.pid}>
                    <td>
                      <bdi>{row.name}</bdi>
                    </td>
                    <td>{row.pid}</td>
                    <td>{bytes(row.received)}/s</td>
                    <td>{bytes(row.sent)}/s</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ))}
    </section>
  );
}
