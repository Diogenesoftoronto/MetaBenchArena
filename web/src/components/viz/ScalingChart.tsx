import { useId } from "react";

import { cn } from "@/lib/cn";
import { ratio } from "@/lib/format";

interface ScalingChartProps {
  /** Observed points: [{ x: log_param, y: score }] */
  points: Array<{ x: number; y: number; label?: string }>;
  fit?: { slope: number; intercept: number; rSquared: number };
  xLabel?: string;
  yLabel?: string;
  width?: number;
  height?: number;
  className?: string;
}

/** A small log-log-ish regression chart used in the diagnostics page. */
export function ScalingChart({
  points,
  fit,
  xLabel = "Log param count",
  yLabel = "Benchmark score",
  width = 480,
  height = 260,
  className,
}: ScalingChartProps) {
  const id = useId();
  const padL = 44;
  const padB = 32;
  const padT = 14;
  const padR = 18;
  const innerW = width - padL - padR;
  const innerH = height - padB - padT;

  const allY = points.map((p) => p.y);
  const yMinv = 0;
  const yMaxv = 1;
  const allX = points.map((p) => p.x);
  const xMinv = Math.min(...allX);
  const xMaxv = Math.max(...allX);
  const xPad = (xMaxv - xMinv) * 0.1 || 1;
  const xLo = xMinv - xPad;
  const xHi = xMaxv + xPad;

  const xFor = (v: number) =>
    padL + ((v - xLo) / (xHi - xLo || 1)) * innerW;
  const yFor = (v: number) =>
    padT + (1 - (v - yMinv) / (yMaxv - yMinv || 1)) * innerH;

  const linePath = (() => {
    if (!fit) return null;
    const xs = [xLo, xHi];
    const ys = xs.map((x) => fit.slope * x + fit.intercept);
    return `M ${xFor(xs[0]!)},${yFor(ys[0]!)} L ${xFor(xs[1]!)},${yFor(ys[1]!)}`;
  })();

  return (
    <svg
      width="100%"
      viewBox={`0 0 ${width} ${height}`}
      className={cn("block", className)}
      role="img"
      aria-label="Observational scaling fit"
    >
      <defs>
        <linearGradient id={`scale-${id}`} x1="0" x2="0" y1="0" y2="1">
          <stop offset="0%" stopColor="#38bdf8" stopOpacity="0.25" />
          <stop offset="100%" stopColor="#38bdf8" stopOpacity="0" />
        </linearGradient>
      </defs>

      {/* gridlines */}
      {[0, 0.25, 0.5, 0.75, 1].map((q) => (
        <g key={q}>
          <line
            x1={padL}
            x2={width - padR}
            y1={yFor(q)}
            y2={yFor(q)}
            stroke="rgba(148,163,184,0.16)"
            strokeWidth={1}
            strokeDasharray={q === 0 ? undefined : "2 4"}
          />
          <text
            x={padL - 6}
            y={yFor(q) + 3}
            textAnchor="end"
            fontSize="10"
            fontFamily="var(--font-mono)"
            fill="rgba(203,213,225,0.55)"
          >
            {ratio(q, 2)}
          </text>
        </g>
      ))}

      {/* axes */}
      <line
        x1={padL}
        x2={padL}
        y1={padT}
        y2={yFor(0)}
        stroke="rgba(148,163,184,0.32)"
      />
      <line
        x1={padL}
        x2={width - padR}
        y1={yFor(0)}
        y2={yFor(0)}
        stroke="rgba(148,163,184,0.32)"
      />

      {/* fit line */}
      {linePath ? (
        <path
          d={linePath}
          fill="none"
          stroke="#818cf8"
          strokeWidth={1.75}
          strokeDasharray="6 4"
        />
      ) : null}

      {/* scatter */}
      {points.map((p, i) => (
        <circle
          key={i}
          cx={xFor(p.x)}
          cy={yFor(p.y)}
          r={5}
          fill="#38bdf8"
          fillOpacity={0.85}
          stroke="#020617"
          strokeWidth={1.5}
        />
      ))}

      {/* axis labels */}
      <text
        x={(padL + width - padR) / 2}
        y={height - 6}
        textAnchor="middle"
        fontSize="10"
        fontFamily="var(--font-mono)"
        fill="rgba(203,213,225,0.7)"
      >
        {xLabel}
      </text>
      <text
        x={-(padT + innerH / 2)}
        y={12}
        textAnchor="middle"
        transform="rotate(-90)"
        fontSize="10"
        fontFamily="var(--font-mono)"
        fill="rgba(203,213,225,0.7)"
      >
        {yLabel}
      </text>

      {/* fit legend */}
      {fit ? (
        <g>
          <text
            x={width - padR}
            y={padT + 4}
            textAnchor="end"
            fontSize="10"
            fontFamily="var(--font-mono)"
            fill="rgba(199,210,254,0.85)"
          >
            slope {fit.slope.toFixed(3)} · R² {fit.rSquared.toFixed(3)}
          </text>
        </g>
      ) : null}
    </svg>
  );
}
