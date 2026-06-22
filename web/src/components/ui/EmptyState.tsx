import { type HTMLAttributes, type ReactNode } from "react";

import { cn } from "@/lib/cn";

interface EmptyStateProps extends HTMLAttributes<HTMLDivElement> {
  icon?: ReactNode;
  title: ReactNode;
  description?: ReactNode;
  action?: ReactNode;
}

export function EmptyState({
  icon,
  title,
  description,
  action,
  className,
  ...rest
}: EmptyStateProps) {
  return (
    <div
      className={cn(
        "flex flex-col items-center text-center py-14 px-6 gap-3",
        className,
      )}
      {...rest}
    >
      {icon ? (
        <div className="text-arena-muted opacity-70">{icon}</div>
      ) : null}
      <div className="text-sm font-semibold text-arena-foreground">{title}</div>
      {description ? (
        <div className="text-xs text-arena-muted max-w-sm">{description}</div>
      ) : null}
      {action ? <div className="mt-2">{action}</div> : null}
    </div>
  );
}
