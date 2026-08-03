import { Circle, CircleOff, Pause } from "lucide-react";
import { titleCase } from "../lib/format";
import type { ConnectionCondition, MonitoringStatus } from "../types-generated/contracts";

export function ConditionPill({ condition }: { condition: ConnectionCondition }) {
  const Icon = condition === "offline" ? CircleOff : Circle;
  return (
    <span className={`condition-pill state-${condition}`}>
      <Icon aria-hidden="true" fill="currentColor" size={8} strokeWidth={0} />
      {titleCase(condition)}
    </span>
  );
}

export function MonitoringPill({ status }: { status: MonitoringStatus }) {
  const paused = status === "paused";
  return (
    <span className={`monitoring-pill ${paused ? "paused" : ""}`}>
      {paused ? <Pause aria-hidden="true" size={12} /> : <span className="live-dot" />}
      {titleCase(status)}
    </span>
  );
}
