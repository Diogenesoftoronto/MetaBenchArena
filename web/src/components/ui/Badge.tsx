import { type HTMLAttributes, type ReactNode } from "react";

import { cn } from "@/lib/cn";

type Tone =
  | "neutral"
  | "brand"
  | "accent"
  | "violet"
  | "success"
  | "warn"
  | "danger";

const TONE_CLASS: Record<Tone, string> = {
  neutral: "bg-arena-500/40 text-ink-200 border-arena-border",
  brand: "bg-brand-500/12 text-brand-300 border-brand-500/30",
  accent: "bg-accent-500/12 text-accent-300 border-accent-500/30",
  violet: "bg-violet-500/12 text-violet-300 border-violet-500/30",
  success: "bg-success-500/12 text-success-300 border-success-500/30",
  warn: "bg-warn-500/12 text-warn-300 border-warn-500/30",
  danger: "bg-danger-500/12 text-danger-300 border-danger-500/30",
};

type Size = "sm" | "md";

const SIZE_CLASS: Record<Size, string> = {
  sm: "text-[0.7rem] px-2 py-0.5 gap-1",
  md: "text-xs px-2.5 py-1 gap-1.5",
};

interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
  tone?: Tone;
  size?: Size;
  dot?: boolean;
  icon?: ReactNode;
}

export function Badge({
  tone = "neutral",
  size = "md",
  dot,
  icon,
  className,
  children,
  ...rest
}: BadgeProps) {
  return (
    <span
      className={cn(
        "inline-flex items-center rounded-full border font-semibold tracking-wide uppercase",
        TONE_CLASS[tone],
        SIZE_CLASS[size],
        className,
      )}
      {...rest}
    >
      {dot ? (
        <span
          className={cn(
            "w-1.5 h-1.5 rounded-full bg-current animate-[ba-pulse_2s_ease-in-out_infinite]",
          )}
        />
      ) : null}
      {icon}
      {children}
    </span>
  );
}

interface TagProps extends HTMLAttributes<HTMLSpanElement> {
  size?: Size;
}

export function Tag({ size = "sm", className, children, ...rest }: TagProps) {
  return (
    <span
      className={cn(
        "ba-chip",
        size === "sm" ? "text-[0.68rem]" : "text-xs",
        className,
      )}
      {...rest}
    >
      {children}
    </span>
  );
}
