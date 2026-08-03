import type { ConnectionCondition } from "../types-generated/contracts";

interface ObservationRibbonProps {
  condition: ConnectionCondition;
  stable: boolean;
  forecastRisk: number | null;
}

export function ObservationRibbon({ condition, stable, forecastRisk }: ObservationRibbonProps) {
  const next =
    forecastRisk === null ? "Learning" : forecastRisk >= 0.5 ? "Risk ahead" : "Likely steady";
  return (
    <div className="observation-ribbon" aria-label="Observation evidence ribbon">
      <svg aria-hidden="true" preserveAspectRatio="none" viewBox="0 0 620 56">
        <path className="ribbon-track" d="M10 31 C 112 30, 156 12, 257 24 S 430 44, 610 19" />
        <path className="ribbon-live" d="M10 31 C 112 30, 156 12, 257 24" />
        <circle className={`ribbon-node state-${condition}`} cx="28" cy="29" r="6" />
        <circle className="ribbon-node neutral" cx="257" cy="24" r="5" />
        <circle className="ribbon-node future" cx="590" cy="21" r="5" />
      </svg>
      <div className="ribbon-labels">
        <span>
          <strong>Now</strong>
          {condition}
        </span>
        <span>
          <strong>Recent</strong>
          {stable ? "Steady" : "Variable"}
        </span>
        <span>
          <strong>Next</strong>
          {next}
        </span>
      </div>
    </div>
  );
}
