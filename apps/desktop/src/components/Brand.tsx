interface BrandProps {
  compact?: boolean;
}

export function OrbitMark({ size = 28 }: { size?: number }) {
  return (
    <svg aria-hidden="true" className="orbit-mark" height={size} viewBox="0 0 48 48" width={size}>
      <path
        d="M35.8 12.8a16.5 16.5 0 1 0 2.9 16.8"
        fill="none"
        stroke="currentColor"
        strokeLinecap="round"
        strokeWidth="3.8"
      />
      <path
        d="M36.9 15.1c3.2 3 4.9 6.5 5.1 10.4"
        fill="none"
        stroke="var(--text-primary)"
        strokeLinecap="round"
        strokeWidth="1.8"
      />
      <circle cx="13.1" cy="14" fill="var(--surface)" r="2.2" />
      <circle cx="11.2" cy="29.8" fill="currentColor" r="1.8" />
      <circle cx="33.2" cy="35.3" fill="var(--surface)" r="2.2" />
    </svg>
  );
}

export function Brand({ compact = false }: BrandProps) {
  return (
    <div className="brand" aria-label="Zodyark">
      <OrbitMark size={compact ? 25 : 30} />
      {!compact && <span>Zodyark</span>}
    </div>
  );
}
