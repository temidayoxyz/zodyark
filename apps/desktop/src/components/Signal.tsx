import { memo } from "react";

export const Signal = memo(function Signal() {
  return (
    <svg viewBox="0 0 1000 200" aria-hidden="true" className="signal" preserveAspectRatio="none">
      {Array.from({ length: 52 }, (_, i) => (
        <path
          key={i}
          d={`M80 ${145 + i * 2} C290 ${215 - i * 4} 375 ${-45 + i * 6} 520 ${75 + i * 1.5} S745 ${-85 + i * 5} 1020 ${-10 + i * 2.7}`}
        />
      ))}
    </svg>
  );
});
