import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { UsagePage } from "./UsagePage";
import type { UsageReport } from "../../types-generated/contracts";

vi.mock("uplot", () => ({
  default: class {
    destroy() {}
    setSize() {}
  },
}));

const hoursAgo = (hours: number) => new Date(Date.now() - hours * 3_600_000).toISOString();

const emptyReport: UsageReport = {
  period: "daily",
  from: hoursAgo(14 * 24),
  to: new Date().toISOString(),
  buckets: [],
  totals: { rx_bytes: 0, tx_bytes: 0 },
  sources: [],
  quota: null,
};

const populatedReport: UsageReport = {
  period: "daily",
  from: hoursAgo(14 * 24),
  to: new Date().toISOString(),
  buckets: [
    {
      start: hoursAgo(30),
      rx_bytes: 1_500_000_000,
      tx_bytes: 150_000_000,
      covered_hours: 22,
      expected_hours: 24,
    },
    {
      start: hoursAgo(6),
      rx_bytes: 2_400_000_000,
      tx_bytes: 300_000_000,
      covered_hours: 6,
      expected_hours: 7,
    },
  ],
  totals: { rx_bytes: 3_900_000_000, tx_bytes: 450_000_000 },
  sources: [
    {
      kind: "local_interface",
      source_id: "Wi-Fi",
      rx_bytes: 3_900_000_000,
      tx_bytes: 450_000_000,
      last_seen_at: new Date().toISOString(),
    },
  ],
  quota: {
    cap_bytes: 500 * 1024 * 1024 * 1024,
    used_bytes: 4_350_000_000,
    period_start: hoursAgo(72),
    period_end: hoursAgo(-720),
    basis: "local_only",
  },
};

const usageMock = vi.fn(() => Promise.resolve(emptyReport));

vi.mock("../../lib/desktop", () => ({
  desktop: {
    usage: (...args: unknown[]) => usageMock(...(args as [])),
    onUsage: vi.fn(() => Promise.resolve(() => undefined)),
  },
}));

function renderPage() {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>
      <UsagePage />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  usageMock.mockClear();
  usageMock.mockImplementation(() => Promise.resolve(emptyReport));
});

describe("Data usage", () => {
  it("explains that unmeasured gaps are never zero-filled", async () => {
    renderPage();
    expect(screen.getByText("Data usage")).toBeVisible();
    expect(screen.getByText(/gaps stay unmeasured instead of showing zero/i)).toBeVisible();
    expect(await screen.findByText(/building usage history/i)).toBeVisible();
  });

  it("shows the honest router notice while only local adapters are measured", async () => {
    renderPage();
    expect(
      await screen.findByText(/phones and other devices are only visible from the router/i),
    ).toBeVisible();
  });

  it("renders period totals, sources, and the quota card when data exists", async () => {
    usageMock.mockImplementation(() => Promise.resolve(populatedReport));
    renderPage();
    expect(await screen.findByText("Monthly data cap")).toBeVisible();
    expect(screen.getByText(/router uplink is not measured yet/i)).toBeVisible();
    expect(screen.getByText("Wi-Fi")).toBeVisible();
    expect(screen.getByText((_, element) => element?.textContent === "3.6 GB down")).toBeVisible();
    expect(screen.getAllByText(/22 of 24 h/).length).toBeGreaterThan(0);
    expect(screen.getAllByText(/6 of 7 h/).length).toBeGreaterThan(0);
  });
});
