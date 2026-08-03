export function Sparkline({ values, label }: { values: number[]; label: string }) {
  if (values.length < 2)
    return <div className="sparkline-empty" aria-label={`${label}: insufficient history`} />;
  const max = Math.max(...values, 1);
  const min = Math.min(...values, 0);
  const span = Math.max(1, max - min);
  const points = values
    .map(
      (value, index) =>
        `${(index / (values.length - 1)) * 100},${36 - ((value - min) / span) * 32}`,
    )
    .join(" ");
  return (
    <svg
      className="sparkline"
      role="img"
      aria-label={label}
      viewBox="0 0 100 40"
      preserveAspectRatio="none"
    >
      <polyline fill="none" points={points} vectorEffect="non-scaling-stroke" />
    </svg>
  );
}
