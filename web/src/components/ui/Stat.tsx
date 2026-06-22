import { type HTMLAttributes, type ReactNode } from "react";

import { cn } from "@/lib/cn";

interface StatProps extends HTMLAttributes<HTMLDivElement> {
  label: ReactNode;
  value: ReactNode;
  hint?: ReactNode;
  trend?: number;
  icon?: ReactNode;
  size?: "sm" | "md" | "lg";
}

const SIZE_LABEL: Record<NonNullable<StatProps["size"]>, string> = {
  sm: "text-[0.7rem]",
  md: "text-xs",
  lg: "text-sm",
};

const SIZE_VALUE: Record<NonNullable<StatProps["size"]>, string> = {
  sm: "text-xl",
  md: "text-2xl",
  lg: "text-3xl",
};

export function Stat({
  label,
  value,
  hint,
  trend,
  icon,
  size = "md",
  className,
  ...rest
}: StatProps) {
  const trendUp = (trend ?? 0) >= 0;
  return (
    <div
      className={cn(
        "flex flex-col gap-1 min-w-0",
        className,
      )}
      {...rest}
    >
      <div className="flex items-center gap-1.5 text-arena-muted">
        {icon ? <span className="shrink-0">{icon}</span> : null}
        <span
          className={cn(
            "uppercase tracking-wider font-semibold truncate",
            SIZE_LABEL[size],
          )}
        >
          {label}
        </span>
      </div>
      <div
        className={cn(
          "font-semibold text-arena-foreground tabular-nums leading-none",
          SIZE_VALUE[size],
        )}
      >
        {value}
      </div>
      {(hint != null || trend != null) && (
        <div className="flex items-center gap-1.5 text-[0.7rem] text-arena-muted">
          {trend != null ? (
            <span
              className={cn(
                "inline-flex items-center gap-0.5 font-semibold",
                trendUp ? "text-success-300" : "text-danger-300",
              )}
            >
              {trendUp ? "▲" : "▼"} {Math.abs(trend).toFixed(1)}%
            </span>
          ) : null}
          {hint ? <span className="truncate">{hint}</span> : null}
        </div>
      )}
    </div>
  );
}
