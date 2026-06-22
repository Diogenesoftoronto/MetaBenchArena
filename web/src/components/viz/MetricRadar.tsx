import { useMemo } from "react";

import { cn } from "@/lib/cn";
import { ratio } from "@/lib/format";
import { METRIC_DEFS, type MetricKey } from "@/lib/domain-constants";
import type { RawMetrics } from "@/types/bench-arena";

interface MetricRadarProps {
  metrics: RawMetrics;
  size?: number;
  className?: string;
  /** Optional second series to compare against. */
  compare?: RawMetrics;
  showLabels?: boolean;
}

const TONE = {
  primary: "#38bdf8",
  compare: "#818cf8",
  axis: "rgba(148, 163, 184, 0.22)",
  label: "#cbd5e1",
};

export function MetricRadar({
  metrics,
  size = 320,
  className,
  compare,
  showLabels = true,
}: MetricRadarProps) {
  const cx = size / 2;
  const cy = size / 2;
  const radius = size / 2 - (showLabels ? 56 : 24);
  const n = METRIC_DEFS.length;

  const angleFor = (i: number) => (i / n) * Math.PI * 2 - Math.PI / 2;
  const pointFor = (value: number, i: number) => {
    const a = angleFor(i);
    const r = value * radius;
    return [cx + r * Math.cos(a), cy + r * Math.sin(a)] as const;
  };

  const seriesPath = useMemo(() => {
    const pts = METRIC_DEFS.map((m, i) => {
      const v = metrics[m.key as MetricKey] ?? 0;
      const [x, y] = pointFor(v, i);
      return `${i === 0 ? "M" : "L"} ${x.toFixed(1)},${y.toFixed(1)}`;
    }).join(" ");
    return `${pts} Z`;
  }, [metrics, radius]);

  const comparePath = useMemo(() => {
    if (!compare) return null;
    const pts = METRIC_DEFS.map((m, i) => {
      const v = compare[m.key as MetricKey] ?? 0;
      const [x, y] = pointFor(v, i);
      return `${i === 0 ? "M" : "L"} ${x.toFixed(1)},${y.toFixed(1)}`;
    }).join(" ");
    return `${pts} Z`;
  }, [compare, radius]);

  return (
    <svg
      width={size}
      height={size}
      viewBox={`0 0 ${size} ${size}`}
      className={cn("block", className)}
      role="img"
      aria-label="Radar chart of the 10 canonical benchmark metrics"
    >
      {/* concentric rings */}
      {[0.25, 0.5, 0.75, 1.0].map((r) => (
        <circle
          key={r}
          cx={cx}
          cy={cy}
          r={r * radius}
          fill="none"
          stroke={TONE.axis}
          strokeWidth={1}
          strokeDasharray={r === 1 ? undefined : "2 4"}
        />
      ))}
      {/* axes */}
      {METRIC_DEFS.map((_, i) => {
        const [x, y] = pointFor(1, i);
        return (
          <line
            key={i}
            x1={cx}
            y1={cy}
            x2={x}
            y2={y}
            stroke={TONE.axis}
            strokeWidth={1}
          />
        );
      })}
      {/* compare series */}
      {comparePath ? (
        <path
          d={comparePath}
          fill={TONE.compare}
          fillOpacity={0.12}
          stroke={TONE.compare}
          strokeWidth={1.5}
          strokeDasharray="4 3"
        />
      ) : null}
      {/* primary series */}
      <path
        d={seriesPath}
        fill={TONE.primary}
        fillOpacity={0.22}
        stroke={TONE.primary}
        strokeWidth={2}
        strokeLinejoin="round"
      />
      {/* vertices */}
      {METRIC_DEFS.map((m, i) => {
        const v = metrics[m.key as MetricKey] ?? 0;
        const [x, y] = pointFor(v, i);
        return (
          <circle
            key={m.key}
            cx={x}
            cy={y}
            r={3}
            fill={TONE.primary}
            stroke="#020617"
            strokeWidth={1}
          />
        );
      })}
      {/* labels */}
      {showLabels
        ? METRIC_DEFS.map((m, i) => {
            const [x, y] = pointFor(1.18, i);
            return (
              <g key={`label-${m.key}`}>
                <text
                  x={x}
                  y={y - 2}
                  textAnchor="middle"
                  fontSize={9}
                  fontFamily="var(--font-mono)"
                  fill={TONE.label}
                  fontWeight={600}
                >
                  {m.short}
                </text>
                <text
                  x={x}
                  y={y + 9}
                  textAnchor="middle"
                  fontSize={8}
                  fontFamily="var(--font-mono)"
                  fill="rgba(203, 213, 225, 0.55)"
                >
                  {ratio(metrics[m.key as MetricKey] ?? 0, 2)}
                </text>
              </g>
            );
          })
        : null}
    </svg>
  );
}
