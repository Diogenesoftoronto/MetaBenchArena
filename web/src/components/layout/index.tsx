import { type HTMLAttributes, type ReactNode } from "react";

import { cn } from "@/lib/cn";

type Width = "sm" | "md" | "lg" | "xl" | "full";

const WIDTH_CLASS: Record<Width, string> = {
  sm: "max-w-3xl",
  md: "max-w-5xl",
  lg: "max-w-6xl",
  xl: "max-w-7xl",
  full: "max-w-none",
};

interface ContainerProps extends HTMLAttributes<HTMLDivElement> {
  width?: Width;
}

export function Container({
  width = "lg",
  className,
  ...rest
}: ContainerProps) {
  return (
    <div
      className={cn(
        "mx-auto w-full px-5 sm:px-6 lg:px-8",
        WIDTH_CLASS[width],
        className,
      )}
      {...rest}
    />
  );
}

interface SectionProps extends HTMLAttributes<HTMLElement> {
  eyebrow?: ReactNode;
  title?: ReactNode;
  subtitle?: ReactNode;
  action?: ReactNode;
  width?: Width;
  divider?: boolean;
}

export function Section({
  eyebrow,
  title,
  subtitle,
  action,
  width = "lg",
  divider,
  className,
  children,
  ...rest
}: SectionProps) {
  return (
    <section
      className={cn(divider && "border-t border-arena-border pt-12 mt-12", className)}
      {...rest}
    >
      <Container width={width}>
        {(eyebrow || title || subtitle || action) && (
          <div className="mb-6 flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
            <div className="space-y-1.5">
              {eyebrow ? (
                <div className="text-[0.7rem] uppercase tracking-[0.2em] font-semibold text-accent-300">
                  {eyebrow}
                </div>
              ) : null}
              {title ? (
                <h2 className="text-xl sm:text-2xl font-bold text-arena-foreground tracking-tight">
                  {title}
                </h2>
              ) : null}
              {subtitle ? (
                <p className="text-sm text-arena-muted max-w-2xl leading-relaxed">
                  {subtitle}
                </p>
              ) : null}
            </div>
            {action ? <div className="shrink-0">{action}</div> : null}
          </div>
        )}
        {children}
      </Container>
    </section>
  );
}

interface GridProps extends HTMLAttributes<HTMLDivElement> {
  cols?: 1 | 2 | 3 | 4 | 6;
  gap?: "sm" | "md" | "lg";
}

const COLS_CLASS: Record<NonNullable<GridProps["cols"]>, string> = {
  1: "grid-cols-1",
  2: "grid-cols-1 sm:grid-cols-2",
  3: "grid-cols-1 sm:grid-cols-2 lg:grid-cols-3",
  4: "grid-cols-1 sm:grid-cols-2 lg:grid-cols-4",
  6: "grid-cols-2 sm:grid-cols-3 lg:grid-cols-6",
};

const GAP_CLASS: Record<NonNullable<GridProps["gap"]>, string> = {
  sm: "gap-3",
  md: "gap-4",
  lg: "gap-6",
};

export function Grid({
  cols = 3,
  gap = "md",
  className,
  ...rest
}: GridProps) {
  return (
    <div
      className={cn("grid", COLS_CLASS[cols], GAP_CLASS[gap], className)}
      {...rest}
    />
  );
}

interface StackProps extends HTMLAttributes<HTMLDivElement> {
  gap?: "xs" | "sm" | "md" | "lg";
}

const STACK_GAP: Record<NonNullable<StackProps["gap"]>, string> = {
  xs: "gap-1",
  sm: "gap-2",
  md: "gap-3",
  lg: "gap-6",
};

export function Stack({ gap = "md", className, ...rest }: StackProps) {
  return <div className={cn("flex flex-col", STACK_GAP[gap], className)} {...rest} />;
}

interface PageHeaderProps extends HTMLAttributes<HTMLElement> {
  eyebrow?: ReactNode;
  title: ReactNode;
  subtitle?: ReactNode;
  actions?: ReactNode;
  meta?: ReactNode;
}

export function PageHeader({
  eyebrow,
  title,
  subtitle,
  actions,
  meta,
  className,
  ...rest
}: PageHeaderProps) {
  return (
    <header
      className={cn(
        "border-b border-arena-border bg-gradient-to-b from-arena-800/80 to-arena-900 py-10",
        className,
      )}
      {...rest}
    >
      <Container>
        <div className="flex flex-col gap-5 lg:flex-row lg:items-end lg:justify-between">
          <div className="space-y-2 min-w-0">
            {eyebrow ? (
              <div className="text-[0.7rem] uppercase tracking-[0.2em] font-semibold text-accent-300">
                {eyebrow}
              </div>
            ) : null}
            <h1 className="text-2xl sm:text-3xl font-bold tracking-tight text-arena-foreground">
              {title}
            </h1>
            {subtitle ? (
              <p className="text-sm text-arena-muted max-w-2xl leading-relaxed">
                {subtitle}
              </p>
            ) : null}
            {meta ? (
              <div className="flex flex-wrap items-center gap-2 pt-1">
                {meta}
              </div>
            ) : null}
          </div>
          {actions ? (
            <div className="flex flex-wrap items-center gap-2 shrink-0">
              {actions}
            </div>
          ) : null}
        </div>
      </Container>
    </header>
  );
}
