import { Link, NavLink, useLocation } from "react-router-dom";
import { type ReactNode, useState } from "react";

import { cn } from "@/lib/cn";
import { Container } from "@/components/layout";
import { Button } from "@/components/ui";
import { PRIMARY_NAV } from "./nav";

export function Logo({ size = 28 }: { size?: number }) {
  return (
    <span
      className="inline-flex items-center justify-center rounded-xl overflow-hidden shrink-0"
      style={{ width: size, height: size }}
      aria-hidden
    >
      <svg viewBox="0 0 64 64" width={size} height={size} fill="none">
        <rect width="64" height="64" rx="14" fill="#0B1220" />
        <rect x="8" y="8" width="48" height="48" rx="10" fill="url(#hdr-g)" />
        <path
          d="M20 44V20h7v9l9-9h8l-11 11 12 13h-8l-10-11v11z"
          fill="#0B1220"
        />
        <defs>
          <linearGradient
            id="hdr-g"
            x1="8"
            y1="8"
            x2="56"
            y2="56"
            gradientUnits="userSpaceOnUse"
          >
            <stop stopColor="#7DD3FC" />
            <stop offset="1" stopColor="#818CF8" />
          </linearGradient>
        </defs>
      </svg>
    </span>
  );
}

export function Wordmark() {
  return (
    <span className="flex items-center gap-2 min-w-0">
      <Logo />
      <span className="flex flex-col leading-none">
        <span className="text-sm font-bold tracking-tight text-arena-foreground">
          Bench Arena
        </span>
        <span className="text-[0.6rem] text-arena-muted uppercase tracking-[0.18em] font-semibold">
          MVP · v0.1
        </span>
      </span>
    </span>
  );
}

interface NavItemProps {
  to: string;
  label: string;
  end?: boolean;
  onClick?: () => void;
  icon?: ReactNode;
}

function NavItem({ to, label, end, onClick }: NavItemProps) {
  const location = useLocation();
  const active = end
    ? location.pathname === to
    : location.pathname === to || location.pathname.startsWith(`${to}/`);
  return (
    <NavLink
      to={to}
      end={end}
      onClick={onClick}
      className={cn(
        "relative px-3 py-1.5 rounded-md text-sm font-medium transition-colors duration-[var(--duration-fast)] [ease:var(--ease-out)]",
        active
          ? "text-arena-foreground bg-arena-700/70"
          : "text-arena-muted hover:text-arena-foreground hover:bg-arena-700/40",
      )}
    >
      {label}
      {active ? (
        <span className="absolute left-3 right-3 -bottom-px h-px bg-gradient-to-r from-transparent via-accent-400 to-transparent" />
      ) : null}
    </NavLink>
  );
}

export function Header() {
  const [open, setOpen] = useState(false);
  return (
    <header className="sticky top-0 z-40 ba-glass border-b border-arena-border">
      <Container width="xl">
        <div className="flex h-16 items-center justify-between gap-4">
          <Link to="/" className="ba-link shrink-0">
            <Wordmark />
          </Link>
          <nav className="hidden lg:flex items-center gap-0.5" aria-label="Primary">
            {PRIMARY_NAV.map((item) => (
              <NavItem key={item.to} to={item.to} label={item.label} />
            ))}
          </nav>
          <div className="hidden lg:flex items-center gap-2 shrink-0">
            <Button variant="outline" size="sm" as={Link} to="/arena">
              <span className="size-1.5 rounded-full bg-success-400 animate-[ba-pulse_2s_ease-in-out_infinite]" />
              Cast a vote
            </Button>
            <Button variant="primary" size="sm" as={Link} to="/leaderboard">
              View leaderboard
            </Button>
          </div>
          <button
            type="button"
            className="lg:hidden p-2 rounded-md text-arena-muted hover:text-arena-foreground hover:bg-arena-700/60 transition-colors"
            aria-expanded={open}
            aria-label="Toggle navigation"
            onClick={() => setOpen((v) => !v)}
          >
            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" strokeWidth="2">
              {open ? (
                <path d="M6 6l12 12M18 6L6 18" strokeLinecap="round" />
              ) : (
                <path d="M3 6h18M3 12h18M3 18h18" strokeLinecap="round" />
              )}
            </svg>
          </button>
        </div>
      </Container>
      {open ? (
        <div className="lg:hidden border-t border-arena-border bg-arena-800/95">
          <Container width="xl" className="py-3 space-y-1">
            {PRIMARY_NAV.map((item) => (
              <NavItem
                key={item.to}
                to={item.to}
                label={item.label}
                onClick={() => setOpen(false)}
              />
            ))}
            <div className="pt-2 flex gap-2">
              <Button variant="primary" size="sm" block as={Link} to="/arena" onClick={() => setOpen(false)}>
                Cast a vote
              </Button>
            </div>
          </Container>
        </div>
      ) : null}
    </header>
  );
}
