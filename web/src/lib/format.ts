/**
 * Formatting helpers for Bench Arena. Pure functions only — no React.
 */

const usdFormatter = new Intl.NumberFormat("en-US", {
  style: "currency",
  currency: "USD",
  maximumFractionDigits: 2,
});

const compactFormatter = new Intl.NumberFormat("en-US", {
  notation: "compact",
  maximumFractionDigits: 1,
});

const pctOneFormatter = new Intl.NumberFormat("en-US", {
  style: "percent",
  maximumFractionDigits: 1,
});

const pctTwoFormatter = new Intl.NumberFormat("en-US", {
  style: "percent",
  maximumFractionDigits: 2,
});

/** 0.623 -> "62.3%" */
export function pct(value: number, digits: 1 | 2 = 1): string {
  const f = digits === 2 ? pctTwoFormatter : pctOneFormatter;
  return f.format(value);
}

/** 0.623 -> "0.623" */
export function ratio(value: number, digits = 3): string {
  return value.toFixed(digits);
}

/** 1250000 -> "1.3M" */
export function compactNum(value: number): string {
  return compactFormatter.format(value);
}

/** "1234.5" USD */
export function moneyUsd(cents: number): string {
  return usdFormatter.format(cents);
}

/** ISO timestamp -> "Mar 20, 2026" */
export function date(iso: string): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  return d.toLocaleDateString("en-US", {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

/** ISO timestamp -> "Mar 20" */
export function dateShort(iso: string): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  return d.toLocaleDateString("en-US", { month: "short", day: "numeric" });
}

/** ISO timestamp -> "2026-03-20T14:00:00Z" -> "Mar 20, 2026 · 14:00 UTC" */
export function dateTime(iso: string): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  const datePart = d.toLocaleDateString("en-US", {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
  const timePart = `${d.getUTCHours().toString().padStart(2, "0")}:${d
    .getUTCMinutes()
    .toString()
    .padStart(2, "0")} UTC`;
  return `${datePart} · ${timePart}`;
}

/** "at_bugfix_001" -> "bugfix 001" */
export function humanizeId(id: string): string {
  return id.replace(/^at_/, "").replace(/_/g, " ");
}

/** Truncate text to N chars, appending an ellipsis when truncated. */
export function truncate(text: string, max: number): string {
  if (text.length <= max) return text;
  return `${text.slice(0, Math.max(0, max - 1)).trimEnd()}…`;
}

/** Convert kebab/snake/camel to "Title Case Words". */
export function titleCase(input: string): string {
  return input
    .replace(/[_-]+/g, " ")
    .replace(/([a-z0-9])([A-Z])/g, "$1 $2")
    .replace(/^\w/, (c) => c.toUpperCase())
    .trim();
}

/** Convert seconds in float fractional form to "2m 14s" / "1h 3m" / "12s". */
export function duration(seconds: number): string {
  if (seconds < 1) return "<1s";
  if (seconds < 60) return `${Math.round(seconds)}s`;
  const m = Math.floor(seconds / 60);
  const s = Math.round(seconds % 60);
  if (m < 60) return s === 0 ? `${m}m` : `${m}m ${s}s`;
  const h = Math.floor(m / 60);
  const mm = Math.round(m % 60);
  return mm === 0 ? `${h}h` : `${h}h ${mm}m`;
}

/** Map a ratio [0,1] to a 3-stop tailwind color class for win-rate viz. */
export function scoreToneClass(value: number): string {
  if (Number.isNaN(value)) return "text-ink-400";
  if (value >= 0.66) return "text-success-400";
  if (value >= 0.5) return "text-accent-300";
  if (value >= 0.4) return "text-warn-400";
  return "text-danger-400";
}
