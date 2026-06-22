/**
 * Site-wide routes shared between the Header nav, the Footer, the
 * `SamePageNav` quick links, and the breadcrumb defaults. Keep these in
 * sync with `router.tsx`.
 */

export interface NavLink {
  label: string;
  to: string;
  description: string;
}

export const PRIMARY_NAV: NavLink[] = [
  {
    label: "Arena",
    to: "/arena",
    description: "Blind A/B comparisons of candidate systems.",
  },
  {
    label: "Leaderboard",
    to: "/leaderboard",
    description: "Benchmarks ranked by downstream win rate.",
  },
  {
    label: "Benchmarks",
    to: "/benchmarks",
    description: "Benchmark cards, items, designers, and validation.",
  },
  {
    label: "Systems",
    to: "/systems",
    description: "Frozen candidate systems produced by improvers.",
  },
  {
    label: "Diagnostics",
    to: "/diagnostics",
    description: "Scaling curves, item discrimination, judge agreement.",
  },
  {
    label: "Survey",
    to: "/survey",
    description: "Post-task structured questionnaires.",
  },
];

export const FOOTER_NAV: { title: string; links: NavLink[] }[] = [
  {
    title: "Arena",
    links: [
      ...PRIMARY_NAV.slice(0, 4),
      ...PRIMARY_NAV.slice(5),
    ],
  },
  {
    title: "Project",
    links: [
      { label: "About", to: "/about", description: "What Bench Arena measures." },
      { label: "Docs", to: "/docs", description: "Data model and scoring spec." },
      { label: "Schema", to: "/schemas", description: "Browse JSON Schemas." },
    ],
  },
];
