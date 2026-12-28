import mark from "../../src-tauri/icons/source.svg";
interface BrandProps {
  compact?: boolean;
}

export function OrbitMark({ size = 28 }: { size?: number }) {
  return <img alt="" width={size} height={size} src={mark} />;
}

export function Brand({ compact = false }: BrandProps) {
  return (
    <div className="brand" aria-label="Zodyark">
      <OrbitMark size={compact ? 25 : 30} />
      {!compact && <span>Zodyark</span>}
    </div>
  );
}
