import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { WeatherPage } from "./WeatherPage";
import type { Forecast } from "../../types-generated/contracts";

const forecast: Forecast = {
  generated_at: new Date().toISOString(),
  readiness: "learning",
  relevant_days: 0,
  windows: [],
  best_window_start: null,
  disclosure: "Zodyark is learning this network. Forecasts become available after 24 hours.",
};

describe("Internet Weather", () => {
  it("uses a clear learning state without false precision", () => {
    render(<WeatherPage forecast={forecast} />);
    expect(screen.getByText("Internet Weather")).toBeVisible();
    expect(screen.getByRole("heading", { name: /learning this network/i })).toBeVisible();
    expect(
      screen.getByText(/unexpected provider or hardware failures cannot be predicted/i),
    ).toBeVisible();
  });
});
