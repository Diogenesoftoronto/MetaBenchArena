import { Link } from "react-router-dom";
import { Fragment, type ReactNode } from "react";

import { cn } from "@/lib/cn";

export interface BreadcrumbItem {
  label: ReactNode;
  to?: string;
}

export function Breadcrumb({
  items,
  className,
}: {
  items: BreadcrumbItem[];
  className?: string;
}) {
  return (
    <nav className={cn("flex items-center gap-1.5 text-xs", className)} aria-label="Breadcrumb">
      {items.map((item, i) => {
        const isLast = i === items.length - 1;
        return (
          <Fragment key={i}>
            {i > 0 ? <span className="text-arena-muted/60">/</span> : null}
            {item.to && !isLast ? (
              <Link
                to={item.to}
                className="text-arena-muted hover:text-accent-300 transition-colors duration-[var(--duration-fast)] [ease:var(--ease-out)]"
              >
                {item.label}
              </Link>
            ) : (
              <span
                className={cn(
                  isLast
                    ? "text-arena-foreground font-medium"
                    : "text-arena-muted",
                )}
              >
                {item.label}
              </span>
            )}
          </Fragment>
        );
      })}
    </nav>
  );
}
