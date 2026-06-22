import {
  type ComponentPropsWithoutRef,
  type ElementType,
  type ReactNode,
} from "react";

import { cn } from "@/lib/cn";

type Variant = "primary" | "secondary" | "ghost" | "danger" | "outline";
type Size = "xs" | "sm" | "md" | "lg";

const VARIANT_CLASSES: Record<Variant, string> = {
  primary:
    "bg-accent-500 hover:bg-accent-400 text-surface-0 font-semibold shadow-[0_8px_24px_-10px_rgba(14,165,233,0.7)]",
  secondary:
    "bg-arena-500/60 hover:bg-arena-500 text-arena-foreground border border-arena-border",
  ghost:
    "bg-transparent hover:bg-arena-700/60 text-arena-muted hover:text-arena-foreground",
  outline:
    "bg-transparent border border-arena-border text-arena-foreground hover:border-accent-400 hover:text-accent-300",
  danger:
    "bg-danger-500 hover:bg-danger-400 text-white font-semibold shadow-[0_8px_24px_-12px_rgba(239,68,68,0.7)]",
};

const SIZE_CLASSES: Record<Size, string> = {
  xs: "text-xs px-2 py-0.5 rounded-md gap-1",
  sm: "text-xs px-3 py-1.5 rounded-md gap-1.5",
  md: "text-sm px-4 py-2 rounded-lg gap-2",
  lg: "text-base px-5 py-2.5 rounded-lg gap-2",
};

const COMMON_CLASSES = cn(
  "inline-flex items-center justify-center font-medium select-none whitespace-nowrap",
  "transition-[background-color,border-color,color,box-shadow,transform] duration-[var(--duration-fast)]",
  "[ease:var(--ease-out)] active:scale-[0.98] disabled:opacity-50 disabled:pointer-events-none",
);

export interface ButtonBaseProps {
  variant?: Variant;
  size?: Size;
  leading?: ReactNode;
  trailing?: ReactNode;
  block?: boolean;
}

type ButtonProps<E extends ElementType> = ButtonBaseProps &
  Omit<ComponentPropsWithoutRef<E>, keyof ButtonBaseProps | "as"> & {
    as?: E;
  };

export function Button<E extends ElementType = "button">({
  as,
  variant = "secondary",
  size = "md",
  leading,
  trailing,
  block,
  className,
  children,
  ...rest
}: ButtonProps<E>) {
  const Element = (as ?? "button") as ElementType;
  return (
    <Element
      className={cn(
        COMMON_CLASSES,
        VARIANT_CLASSES[variant],
        SIZE_CLASSES[size],
        block && "w-full",
        className,
      )}
      {...rest}
    >
      {leading}
      {children}
      {trailing}
    </Element>
  );
}

export type ButtonPropsWithLink = ButtonProps<typeof import("react-router-dom").Link>;
