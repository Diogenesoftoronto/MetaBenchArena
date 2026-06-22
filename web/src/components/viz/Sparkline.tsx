import { useId } from "react";

import { cn } from "@/lib/cn";

interface SparklineProps {
  data: number[];
  width?: number;
  height?: number;
  className?: string;
  tone?: "accent" | "success" | "warn" | "danger" | "violet" | "neutral";
  fill?: boolean;
  strokeWidth?: number;
  showDots?: boolean;
  /** Min/max for y-axis. Defaults to data extent. */
  yMin?: number;
  yMax?: number;
  ariaLabel?: string;
}

const STROKE: Record<NonNullable<SparklineProps["tone"]>, string> = {
  accent: "#38bdf8",
  success: "#34d399",
  warn: "#fbbf24",
  danger: "#f87171",
  violet: "#818cf8",
  neutral: "#94a3b8",
};

export function Sparkline({
  data,
  width = 120,
  height = 32,
  className,
  tone = "accent",
  fill = true,
  strokeWidth = 1.75,
  showDots = false,
  yMin,
  yMax,
  ariaLabel,
}: SparklineProps) {
  const id = useId();
  if (data.length === 0) {
    return <svg width={width} height={height} className={className} />;
  }
  const xs = data.length;
  const yMinv = yMin ?? Math.min(...data);
  const yMaxv = yMax ?? Math.max(...data);
  const yRange = yMaxv - yMinv || 1;
  const pad = strokeWidth + 1;
  const innerH = height - pad * 2;
  const xFor = (i: number) => (xs <= 1 ? width / 2 : (i / (xs - 1)) * width);
  const yFor = (v: number) =>
    pad + (1 - (v - yMinv) / yRange) * innerH;

  const linePoints = data.map((v, i) => `${xFor(i)},${yFor(v)}`).join(" ");
  const areaPath =
    data.length > 0
      ? `M ${xFor(0)},${height - pad} L ${data
          .map((v, i) => `${xFor(i)},${yFor(v)}`)
          .join(" L ")} L ${xFor(data.length - 1)},${height - pad} Z`
      : "";

  return (
    <svg
      width={width}
      height={height}
      viewBox={`0 0 ${width} ${height}`}
      preserveAspectRatio="none"
      className={className}
      role="img"
      aria-label={ariaLabel ?? `Sparkline of ${data.length} points`}
    >
      <defs>
        <linearGradient id={`spark-${id}`} x1="0" x2="0" y1="0" y2="1">
          <stop offset="0%" stopColor={STROKE[tone]} stopOpacity="0.32" />
          <stop offset="100%" stopColor={STROKE[tone]} stopOpacity="0" />
        </linearGradient>
      </defs>
      {fill && data.length > 0 ? (
        <path d={areaPath} fill={`url(#spark-${id})`} stroke="none" />
      ) : null}
      {data.length > 1 ? (
        <polyline
          points={linePoints}
          fill="none"
          stroke={STROKE[tone]}
          strokeWidth={strokeWidth}
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      ) : (
        <circle
          cx={width / 2}
          cy={height / 2}
          r={strokeWidth + 1}
          fill={STROKE[tone]}
        />
      )}
      {showDots ? (
        data.map((v, i) => (
          <circle
            key={i}
            cx={xFor(i)}
            cy={yFor(v)}
            r={1.4}
            fill={STROKE[tone]}
          />
        ))
      ) : null}
    </svg>
  );
}
