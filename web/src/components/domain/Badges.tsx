import { Badge, type BadgeProps } from "@/components/ui";

import type { ScoringMethod, CandidateSystemKind } from "@/types/bench-arena";

import {
  SCORING_METHOD_LABEL,
  SYSTEM_KIND_LABEL,
} from "@/lib/domain-constants";

interface ScoringMethodBadgeProps {
  method?: ScoringMethod;
  size?: "sm" | "md";
}

const TONES: Record<ScoringMethod, BadgeProps["tone"]> = {
  execution: "success",
  exact_match: "accent",
  rubric: "violet",
  llm_judge: "warn",
  human_preference: "brand",
};

export function ScoringMethodBadge({ method, size = "sm" }: ScoringMethodBadgeProps) {
  if (!method) return null;
  return (
    <Badge size={size} tone={TONES[method]}>
      {SCORING_METHOD_LABEL[method]}
    </Badge>
  );
}

interface SystemKindBadgeProps {
  kind?: CandidateSystemKind;
  size?: "sm" | "md";
}

export function SystemKindBadge({ kind, size = "sm" }: SystemKindBadgeProps) {
  if (!kind) return null;
  return (
    <Badge size={size} tone="violet">
      {SYSTEM_KIND_LABEL[kind]}
    </Badge>
  );
}
