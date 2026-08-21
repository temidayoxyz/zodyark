import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { Onboarding } from "./Onboarding";
import type { AppSettings } from "../../types-generated/contracts";

const settings: AppSettings = {
  onboarding_complete: false,
  monitoring_profile: "balanced",
  start_at_login: false,
  outage_notifications: true,
  forecast_warnings: true,
  keep_running_on_close: true,
  retention_days: 30,
  theme: "system",
  debug_logging: false,
  usage_tracking_enabled: true,
  router_usage_polling_enabled: false,
  usage_retention_days: 400,
  monthly_data_cap_gib: null,
};

describe("onboarding", () => {
  it("allows a no-router, no-AI completion path", () => {
    const complete = vi.fn();
    render(<Onboarding initialSettings={settings} saving={false} onComplete={complete} />);
    expect(screen.getByText("Know what your internet is doing.")).toBeVisible();
    for (let index = 0; index < 4; index += 1)
      fireEvent.click(screen.getByRole("button", { name: /continue/i }));
    fireEvent.click(screen.getByRole("button", { name: /start monitoring/i }));
    expect(complete).toHaveBeenCalledWith(
      expect.objectContaining({ onboarding_complete: true, monitoring_profile: "balanced" }),
      undefined,
    );
  });

  it("explains privacy before monitoring", () => {
    render(<Onboarding initialSettings={settings} saving={false} onComplete={() => undefined} />);
    fireEvent.click(screen.getByRole("button", { name: /continue/i }));
    expect(screen.getByText("No browsing or DNS-query history")).toBeVisible();
    expect(screen.getByText("No packet contents or traffic interception")).toBeVisible();
  });
});
