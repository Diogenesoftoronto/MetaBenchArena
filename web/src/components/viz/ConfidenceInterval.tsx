import { cn } from "@/lib/cn";

interface ConfidenceIntervalProps {
  value: number;
  low?: number;
  high?: number;
  className?: string;
  width?: number;
  height?: number;
  scaleMin?: number;
  scaleMax?: number;
  label?: string;
}

/**
 * Horizontal axis plot of a point estimate with a confidence-interval bar.
 * Renders as inline SVG so it composes with text without breaking layout.
 * Default domain [0, 1] (matches win-rate / preference-rate ratios).
 */
export function ConfidenceInterval({
  value,
  low,
  high,
  className,
  width = 120,
  height = 22,
  scaleMin = 0,
  scaleMax = 1,
  label,
}: ConfidenceIntervalProps) {
  const clamp = (n: number) =>
    Math.max(scaleMin, Math.min(scaleMax, n));
  const range = scaleMax - scaleMin || 1;
  const xFor = (n: number) => ((clamp(n) - scaleMin) / range) * width;

  const pointX = xFor(value);
  const lowX = xFor(low ?? value);
  const highX = xFor(high ?? value);
  const midY = height / 2;

  return (
    <div className={cn("flex items-center gap-2", className)}>
      <svg
        width={width}
        height={height}
        viewBox={`0 0 ${width} ${height}`}
        role="img"
        aria-label={label ?? `Point estimate ${value.toFixed(3)} with CI ${low ?? value}–${high ?? value}`}
      >
        {/* track */}
        <rect
          x={0}
          y={midY - 1}
          width={width}
          height={2}
          rx={1}
          fill="rgba(148, 163, 184, 0.18)"
        />
        {/* gridlines at quartiles */}
        {[0.25, 0.5, 0.75].map((q) => (
          <line
            key={q}
            x1={xFor(scaleMin + range * q)}
            x2={xFor(scaleMin + range * q)}
            y1={midY - 3}
            y2={midY + 3}
            stroke="rgba(148, 163, 184, 0.28)"
            strokeWidth={1}
          />
        ))}
        {/* CI bar */}
        {low != null || high != null ? (
          <line
            x1={lowX}
            x2={highX}
            y1={midY}
            y2={midY}
            stroke="#7dd3fc"
            strokeWidth={3}
            strokeLinecap="round"
          />
        ) : null}
        {/* CI caps */}
        {low != null ? (
          <line
            x1={lowX}
            x2={lowX}
            y1={midY - 4}
            y2={midY + 4}
            stroke="#7dd3fc"
            strokeWidth={1.5}
            strokeLinecap="round"
          />
        ) : null}
        {high != null ? (
          <line
            x1={highX}
            x2={highX}
            y1={midY - 4}
            y2={midY + 4}
            stroke="#7dd3fc"
            strokeWidth={1.5}
            strokeLinecap="round"
          />
        ) : null}
        {/* point estimate */}
        <circle
          cx={pointX}
          cy={midY}
          r={4}
          fill="white"
          stroke="#0EA5E9"
          strokeWidth={1.5}
        />
      </svg>
      {label ? (
        <span className="text-[0.7rem] text-arena-muted tabular-nums">
          {label}
        </span>
      ) : null}
    </div>
  );
}
