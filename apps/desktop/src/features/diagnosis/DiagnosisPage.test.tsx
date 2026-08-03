import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { DiagnosisPage } from "./DiagnosisPage";
import type { Diagnosis } from "../../types-generated/contracts";

const diagnosis: Diagnosis = {
  id: "1",
  created_at: new Date().toISOString(),
  diagnosis_type: "packet_loss",
  severity: "warning",
  confidence: 0.82,
  title: "Packet loss is disrupting the connection",
  explanation: "Repeated requests are failing.",
  evidence: [
    {
      metric: "packet_loss_percent",
      observed_value: 8,
      comparison: "above",
      threshold_or_baseline: 3,
      observed_at: new Date().toISOString(),
      source: "universal_probe",
    },
  ],
  recommendations: [
    {
      id: "ethernet",
      title: "Compare with Ethernet",
      description: "Separate Wi-Fi from the upstream path.",
      action_kind: "guidance",
      risk: "none",
    },
  ],
  is_active: true,
  contributing_factors: ["high_jitter"],
  limitation: "The exact upstream location cannot be determined from end-device evidence alone.",
};

describe("diagnosis evidence", () => {
  it("separates observation, interpretation, and recommendation", () => {
    render(<DiagnosisPage diagnosis={diagnosis} activities={[]} />);
    expect(screen.getByText("Observation")).toBeVisible();
    expect(screen.getByText("Interpretation")).toBeVisible();
    expect(screen.getByText("Recommended actions")).toBeVisible();
    expect(screen.getByText("Compare with Ethernet")).toBeVisible();
  });
});
