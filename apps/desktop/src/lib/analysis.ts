import type { NetworkSnapshot } from "../types-generated/contracts";
export function summarize(points: NetworkSnapshot[]) {
  const latency = points
    .flatMap((p) => (p.latency_ms === null ? [] : [p.latency_ms]))
    .sort((a, b) => a - b);
  const quantile = (q: number) =>
    latency.length ? latency[Math.ceil(q * latency.length) - 1]!.toFixed(1) + " ms" : "Unavailable";
  return [
    ["Observations", String(points.length)],
    ["Offline samples", String(points.filter((p) => p.condition === "offline").length)],
    ["Median latency", quantile(0.5)],
    ["P95 latency", latency.length >= 20 ? quantile(0.95) : "Need 20 readings"],
    ["Latency readings", String(latency.length)],
  ];
}
