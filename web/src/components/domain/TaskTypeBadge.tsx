import { Badge, type BadgeProps } from "@/components/ui";
import { cn } from "@/lib/cn";
import { titleCase } from "@/lib/format";

import type { BenchmarkTaskType } from "@/types/bench-arena";

const TONES: Record<BenchmarkTaskType, BadgeProps["tone"]> = {
  bug_fix: "danger",
  add_feature_with_tests: "accent",
  refactor_no_behavior_change: "violet",
  ci_repair: "warn",
  perf_improvement: "success",
  test_writing: "brand",
  code_review: "neutral",
};

const LABELS: Record<BenchmarkTaskType, string> = {
  bug_fix: "Bug Fix",
  add_feature_with_tests: "Feature",
  refactor_no_behavior_change: "Refactor",
  ci_repair: "CI Repair",
  perf_improvement: "Perf",
  test_writing: "Test-Writing",
  code_review: "Review",
};

interface TaskTypeBadgeProps {
  taskType?: BenchmarkTaskType;
  fallback?: string;
  size?: "sm" | "md";
  className?: string;
}

export function TaskTypeBadge({
  taskType,
  fallback,
  size = "sm",
  className,
}: TaskTypeBadgeProps) {
  if (!taskType) {
    if (!fallback) return null;
    return (
      <Badge size={size} tone="neutral" className={className}>
        {titleCase(fallback)}
      </Badge>
    );
  }
  return (
    <Badge size={size} tone={TONES[taskType]} className={cn(className)}>
      {LABELS[taskType]}
    </Badge>
  );
}
