import { Card, Tag, Badge } from "@/components/ui";
import { Container } from "@/components/layout";
import { Link } from "react-router-dom";

import { ARENA_DOMAIN } from "@/lib/domain-constants";

export function DomainPill({ withName = true }: { withName?: boolean }) {
  return (
    <Link
      to={`/domains/${ARENA_DOMAIN.slug}`}
      className="inline-flex items-center gap-2 rounded-full border border-arena-border bg-arena-700/40 px-2.5 py-1 hover:border-accent-400/50 transition-colors duration-[var(--duration-fast)] [ease:var(--ease-out)]"
    >
      <span className="size-1.5 rounded-full bg-accent-400" />
      <span className="text-xs text-arena-foreground/90 font-medium">
        {ARENA_DOMAIN.name}
      </span>
      {withName ? (
        <span className="text-[0.7rem] text-arena-muted">
          {ARENA_DOMAIN.slug}
        </span>
      ) : null}
    </Link>
  );
}

export function DomainCard({ compact }: { compact?: boolean }) {
  return (
    <Card inset={compact ? "sm" : "md"}>
      <div className="flex items-start gap-3">
        <span
          className="grid place-items-center h-10 w-10 rounded-lg bg-accent-500/15 text-accent-300 text-lg font-bold"
          aria-hidden
        >
          {"</>"}
        </span>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <h3 className="text-sm font-bold text-arena-foreground">
              {ARENA_DOMAIN.name}
            </h3>
            <Badge tone="accent" size="sm" dot>
              MVP
            </Badge>
          </div>
          <p className="text-xs text-arena-muted mt-1 leading-relaxed">
            {ARENA_DOMAIN.description}
          </p>
          {!compact ? (
            <p className="text-[0.7rem] text-arena-muted/80 mt-2 italic">
              {ARENA_DOMAIN.intendedConstruct}
            </p>
          ) : null}
        </div>
      </div>
      {!compact ? (
        <>
          <div className="mt-3 ba-divider" />
          <div className="mt-3 flex flex-wrap gap-1.5">
            {ARENA_DOMAIN.tags.map((t) => (
              <Tag key={t}>{t}</Tag>
            ))}
            <Tag>v1</Tag>
          </div>
        </>
      ) : null}
    </Card>
  );
}

export function DomainEmptyState({ to = "/leaderboard" }: { to?: string }) {
  return (
    <Container className="py-20">
      <Card inset="lg" className="text-center max-w-xl mx-auto">
        <div className="mx-auto mb-4 grid place-items-center h-12 w-12 rounded-full bg-arena-700 text-arena-muted">
          <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" strokeWidth="2">
            <circle cx="12" cy="12" r="9" />
            <path d="M9 12l2 2 4-4" strokeLinecap="round" strokeLinejoin="round" />
          </svg>
        </div>
        <h3 className="text-base font-semibold text-arena-foreground">
          One domain live — many on the roadmap
        </h3>
        <p className="text-xs text-arena-muted mt-2">
          Coding-agent is the MVP domain. Survey, research-assistant, and
          program-benchmark domains ship once the learned composite passes
          stability.
        </p>
      </Card>
    </Container>
  );
}
