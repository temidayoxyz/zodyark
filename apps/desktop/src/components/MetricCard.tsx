import * as Tooltip from "@radix-ui/react-tooltip";
import { ArrowDownRight, ArrowRight, ArrowUpRight } from "lucide-react";
import type { ReactNode } from "react";

interface MetricCardProps {
  label: string;
  value: ReactNode;
  description: string;
  freshness: string;
  trend?: "up" | "down" | "flat";
  worseWhenUp?: boolean;
}

export function MetricCard({
  label,
  value,
  description,
  freshness,
  trend = "flat",
  worseWhenUp = true,
}: MetricCardProps) {
  const TrendIcon = trend === "up" ? ArrowUpRight : trend === "down" ? ArrowDownRight : ArrowRight;
  const tone =
    trend === "flat" ? "neutral" : (trend === "up") === worseWhenUp ? "negative" : "positive";
  return (
    <Tooltip.Provider delayDuration={350}>
      <Tooltip.Root>
        <Tooltip.Trigger asChild>
          <article className="metric-card" tabIndex={0}>
            <div className="metric-topline">
              <span>{label}</span>
              <TrendIcon aria-label={`${trend} trend`} className={`trend-${tone}`} size={15} />
            </div>
            <div className="metric-value">{value}</div>
            <div className="metric-freshness">Updated {freshness}</div>
          </article>
        </Tooltip.Trigger>
        <Tooltip.Portal>
          <Tooltip.Content className="tooltip-content" sideOffset={8}>
            {description}
            <Tooltip.Arrow className="tooltip-arrow" />
          </Tooltip.Content>
        </Tooltip.Portal>
      </Tooltip.Root>
    </Tooltip.Provider>
  );
}
