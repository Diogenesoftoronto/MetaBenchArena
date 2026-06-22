import { cn } from "@/lib/cn";
import { ratio } from "@/lib/format";

interface WinRateBarProps {
  label: string;
  value: number;
  secondaryLabel?: string;
  tone?: "accent" | "success" | "warn" | "danger" | "neutral";
  showValue?: boolean;
}

const TONE: Record<NonNullable<WinRateBarProps["tone"]>, string> = {
  accent: "from-accent-500 to-accent-300",
  success: "from-success-500 to-success-300",
  warn: "from-warn-500 to-warn-300",
  danger: "from-danger-500 to-danger-300",
  neutral: "from-ink-500 to-ink-400",
};

function toneForValue(v: number) {
  if (v >= 0.6) return "success" as const;
  if (v >= 0.5) return "accent" as const;
  if (v >= 0.4) return "warn" as const;
  return "danger" as const;
}

export function WinRateBar({
  label,
  value,
  secondaryLabel,
  tone,
  showValue = true,
}: WinRateBarProps) {
  const t = tone ?? toneForValue(value);
  const pct = Math.max(0, Math.min(1, value)) * 100;
  return (
    <div className="flex flex-col gap-1 min-w-0">
      <div className="flex items-baseline justify-between gap-2 text-xs">
        <span className="font-medium text-arena-foreground truncate">
          {label}
        </span>
        <div className="flex items-baseline gap-1.5 shrink-0">
          {secondaryLabel ? (
            <span className="text-[0.7rem] text-arena-muted">
              {secondaryLabel}
            </span>
          ) : null}
          {showValue ? (
            <span className="tabular-nums text-sm font-semibold text-arena-foreground">
              {ratio(value)}
            </span>
          ) : null}
        </div>
      </div>
      <div className="h-2 w-full rounded-full bg-arena-900/80 overflow-hidden">
        <div
          className={cn(
            "h-full rounded-full bg-gradient-to-r transition-[width] duration-[var(--duration-base)] [ease:var(--ease-out)]",
            TONE[t],
          )}
          style={{ width: `${pct}%` }}
        />
      </div>
    </div>
  );
}
