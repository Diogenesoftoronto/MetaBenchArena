import { Link } from "react-router-dom";

import { Container } from "@/components/layout";
import { Logo } from "./Header";
import { FOOTER_NAV } from "./nav";

export function Footer() {
  const year = new Date().getUTCFullYear();
  return (
    <footer className="mt-16 border-t border-arena-border bg-arena-900/80">
      <Container width="xl">
        <div className="py-10 grid gap-8 md:grid-cols-[1.3fr_1fr_1fr_1fr]">
          <div className="space-y-3 max-w-xs">
            <Logo size={32} />
            <p className="text-xs text-arena-muted leading-relaxed">
              Bench Arena ranks benchmarks by whether systems improved
              against them actually win on held-out real-world tasks.
            </p>
            <p className="text-[0.7rem] text-arena-muted">
              Open-source under MIT / Apache-2.0.
            </p>
          </div>
          {FOOTER_NAV.map((group) => (
            <nav
              key={group.title}
              className="space-y-2"
              aria-label={group.title}
            >
              <div className="text-[0.7rem] uppercase tracking-[0.18em] font-semibold text-arena-muted">
                {group.title}
              </div>
              <ul className="space-y-1.5">
                {group.links.map((link) => (
                  <li key={link.to}>
                    <Link
                      to={link.to}
                      className="text-sm text-arena-foreground/80 hover:text-accent-300 transition-colors duration-[var(--duration-fast)] [ease:var(--ease-out)]"
                    >
                      {link.label}
                    </Link>
                  </li>
                ))}
              </ul>
            </nav>
          ))}
        </div>
        <div className="py-5 border-t border-arena-border flex flex-col sm:flex-row items-center justify-between gap-2 text-[0.7rem] text-arena-muted">
          <span>
            © {year} Bench Arena contributors · Built for the bench arena MVP
          </span>
          <span className="font-mono">
            scoring_model.v0.1 · seed 0xBA51E2A4E11C7
          </span>
        </div>
      </Container>
    </footer>
  );
}
