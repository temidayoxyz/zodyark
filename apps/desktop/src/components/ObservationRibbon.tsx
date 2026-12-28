import type { ConnectionCondition } from "../types-generated/contracts";

interface ObservationRibbonProps {
  condition: ConnectionCondition;
  stable: boolean | null;
  forecastRisk: number | null;
}

export function ObservationRibbon({ condition, stable, forecastRisk }: ObservationRibbonProps) {
  const next =
    forecastRisk === null ? "Learning" : forecastRisk >= 0.5 ? "Risk ahead" : "Likely steady";
  return (
    <div className="observation-ribbon" aria-label="Observation evidence ribbon">
      <div className="ribbon-labels">
        <span>
          <strong>Now</strong>
          {condition}
        </span>
        <span>
          <strong>Recent</strong>
          {stable === null ? "Learning" : stable ? "Steady" : "Variable"}
        </span>
        <span>
          <strong>Next</strong>
          {next}
        </span>
      </div>
    </div>
  );
}
