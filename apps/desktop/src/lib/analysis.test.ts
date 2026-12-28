import { expect, it } from "vitest";
import { summarize } from "./analysis";
import { desktop } from "./desktop";
it("reports missing latency separately and requires enough tail samples", async () => {
  const { snapshot } = await desktop.bootstrap();
  const missing = { ...snapshot, latency_ms: null, condition: "offline" as const };
  expect(Object.fromEntries(summarize([missing]))).toMatchObject({
    "Offline samples": "1",
    "Median latency": "Unavailable",
    "P95 latency": "Need 20 readings",
  });
  const rows = Array.from({ length: 20 }, (_, i) => ({ ...snapshot, latency_ms: 20 - i }));
  expect(Object.fromEntries(summarize([...rows, missing]))).toMatchObject({
    "Median latency": "10.0 ms",
    "P95 latency": "19.0 ms",
    "Latency readings": "20",
  });
});
