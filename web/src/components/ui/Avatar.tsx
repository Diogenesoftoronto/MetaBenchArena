import { type HTMLAttributes } from "react";

import { cn } from "@/lib/cn";

interface AvatarProps extends HTMLAttributes<HTMLSpanElement> {
  label: string;
  size?: "xs" | "sm" | "md" | "lg";
  tone?: "neutral" | "accent" | "violet" | "success" | "warn" | "danger";
  square?: boolean;
}

const SIZE_CLASS: Record<NonNullable<AvatarProps["size"]>, string> = {
  xs: "h-5 w-5 text-[0.6rem]",
  sm: "h-7 w-7 text-[0.7rem]",
  md: "h-9 w-9 text-xs",
  lg: "h-12 w-12 text-sm",
};

const TONE_CLASS: Record<NonNullable<AvatarProps["tone"]>, string> = {
  neutral: "bg-arena-500/50 text-ink-200",
  accent: "bg-accent-500/18 text-accent-300",
  violet: "bg-violet-500/18 text-violet-300",
  success: "bg-success-500/18 text-success-300",
  warn: "bg-warn-500/18 text-warn-300",
  danger: "bg-danger-500/18 text-danger-300",
};

/** Pick a deterministic tone from a string seed so the same provider
 *  always renders with the same color. */
export function toneFromString(input: string): AvatarProps["tone"] {
  const palette: AvatarProps["tone"][] = [
    "accent",
    "violet",
    "success",
    "warn",
    "danger",
    "neutral",
  ];
  let sum = 0;
  for (let i = 0; i < input.length; i++) sum = (sum + input.charCodeAt(i)) % 997;
  return palette[sum % palette.length]!;
}

export function Avatar({
  label,
  size = "md",
  tone,
  square,
  className,
  ...rest
}: AvatarProps) {
  const initials = label
    .split(/[\s_./-]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((s) => s.charAt(0).toUpperCase())
    .join("");
  return (
    <span
      className={cn(
        "inline-flex items-center justify-center font-semibold uppercase select-none",
        SIZE_CLASS[size],
        TONE_CLASS[tone ?? toneFromString(label)],
        square ? "rounded-md" : "rounded-full",
        "border border-arena-border",
        className,
      )}
      title={label}
      {...rest}
    >
      {initials || "?"}
    </span>
  );
}
