import { cn } from "@/lib/cn";

interface ProgressProps {
  value: number;
  max?: number;
  size?: "xs" | "sm" | "md" | "lg";
  tone?: "neutral" | "accent" | "success" | "warn" | "danger";
  showLabel?: boolean;
  label?: string;
  className?: string;
  trackClassName?: string;
  barClassName?: string;
}

const SIZE_CLASS: Record<NonNullable<ProgressProps["size"]>, string> = {
  xs: "h-1",
  sm: "h-1.5",
  md: "h-2.5",
  lg: "h-4",
};

const TONE_CLASS: Record<NonNullable<ProgressProps["tone"]>, string> = {
  neutral: "from-ink-500 to-ink-400",
  accent: "from-accent-500 to-accent-300",
  success: "from-success-500 to-success-300",
  warn: "from-warn-500 to-warn-300",
  danger: "from-danger-500 to-danger-300",
};

export function Progress({
  value,
  max = 1,
  size = "sm",
  tone = "accent",
  showLabel,
  label,
  className,
  trackClassName,
  barClassName,
}: ProgressProps) {
  const pct = Math.max(0, Math.min(1, value / max));
  return (
    <div className={cn("flex flex-col gap-1", className)}>
      {showLabel ? (
        <div className="flex items-center justify-between text-[0.7rem] text-arena-muted">
          <span className="font-semibold tracking-wide uppercase">
            {label ?? "Progress"}
          </span>
          <span className="tabular-nums">{Math.round(pct * 100)}%</span>
        </div>
      ) : null}
      <div
        className={cn(
          "w-full rounded-full overflow-hidden bg-arena-900/70",
          SIZE_CLASS[size],
          trackClassName,
        )}
        role="progressbar"
        aria-valuenow={value}
        aria-valuemin={0}
        aria-valuemax={max}
      >
        <div
          className={cn(
            "h-full rounded-full bg-gradient-to-r transition-[width] duration-[var(--duration-base)] [ease:var(--ease-out)]",
            TONE_CLASS[tone],
            barClassName,
          )}
          style={{ width: `${pct * 100}%` }}
        />
      </div>
    </div>
  );
}
