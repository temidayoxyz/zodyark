import { memo } from "react";
export const DotMeter = memo(function DotMeter({
  score,
  label,
  unit,
}: {
  score: number | null;
  label: string;
  unit: string;
}) {
  return (
    <div className="meter">
      <svg viewBox="0 0 240 126" aria-hidden="true">
        {Array.from({ length: 61 }, (_, i) => (
          <g
            key={i}
            transform={`rotate(${i * 3} 120 120)`}
            fill={
              score !== null && score > 0 && i <= score * 0.6 ? "var(--dots,#c2ff90)" : "#ffffff36"
            }
          >
            {[7, 14, 21, 28].map((x) => (
              <circle key={x} cx={x} cy="120" r="2.05" />
            ))}
          </g>
        ))}
      </svg>
      <b>
        {score === null ? "—" : Math.round(score)}
        <small>{unit}</small>
      </b>
      <span>{label}</span>
    </div>
  );
});
