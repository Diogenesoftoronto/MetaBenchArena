import { Badge } from "@/components/ui";
import {
  DIFFICULTY_LABEL,
  difficultyTone,
} from "@/lib/domain-constants";
import type { Difficulty } from "@/types/bench-arena";

import { cn } from "@/lib/cn";

interface DifficultyBadgeProps {
  difficulty: Difficulty;
  size?: "sm" | "md";
}

export function DifficultyBadge({ difficulty, size }: DifficultyBadgeProps) {
  const tone = difficultyTone(difficulty);
  return (
    <Badge
      size={size ?? "sm"}
      tone="neutral"
      className={cn(
        "border",
        tone.text,
        tone.bg,
        tone.border,
      )}
    >
      {DIFFICULTY_LABEL[difficulty]}
    </Badge>
  );
}
