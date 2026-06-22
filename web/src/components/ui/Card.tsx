import { type HTMLAttributes, type ReactNode } from "react";

import { cn } from "@/lib/cn";

interface CardProps extends HTMLAttributes<HTMLDivElement> {
  interactive?: boolean;
  inset?: "none" | "sm" | "md" | "lg";
}

const INSET: Record<NonNullable<CardProps["inset"]>, string> = {
  none: "p-0",
  sm: "p-3",
  md: "p-5",
  lg: "p-7",
};

export function Card({
  interactive,
  inset = "md",
  className,
  children,
  ...rest
}: CardProps) {
  return (
    <div
      className={cn(
        "ba-card",
        INSET[inset],
        interactive &&
          "transition-[border-color,transform,box-shadow] duration-[var(--duration-base)] [ease:var(--ease-out)] hover:-translate-y-0.5 hover:border-accent-400/40 hover:shadow-[var(--shadow-pop)] cursor-pointer",
        className,
      )}
      {...rest}
    >
      {children}
    </div>
  );
}

interface CardHeaderProps extends HTMLAttributes<HTMLDivElement> {
  title: ReactNode;
  subtitle?: ReactNode;
  icon?: ReactNode;
  action?: ReactNode;
}

export function CardHeader({
  title,
  subtitle,
  icon,
  action,
  className,
  ...rest
}: CardHeaderProps) {
  return (
    <div
      className={cn(
        "flex items-start gap-3 mb-4",
        className,
      )}
      {...rest}
    >
      {icon ? <div className="shrink-0 mt-0.5">{icon}</div> : null}
      <div className="min-w-0 flex-1">
        <div className="text-sm font-semibold text-arena-foreground leading-tight">
          {title}
        </div>
        {subtitle ? (
          <div className="text-xs text-arena-muted mt-0.5">{subtitle}</div>
        ) : null}
      </div>
      {action ? <div className="shrink-0">{action}</div> : null}
    </div>
  );
}

export function CardBody({
  className,
  ...rest
}: HTMLAttributes<HTMLDivElement>) {
  return <div className={cn("text-sm text-arena-foreground/90", className)} {...rest} />;
}

export function CardFooter({
  className,
  ...rest
}: HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn(
        "mt-4 pt-3 border-t border-arena-border flex items-center justify-between gap-2",
        className,
      )}
      {...rest}
    />
  );
}
