/**
 * Judge panel fixture loader. Mirrors the Rust fixture at
 * `benchbench/fixtures/judge-panels.json`.
 */

import type { JudgePanel } from "@/types/bench-arena";
import raw from "@bench/fixtures/judge-panels.json";

export const JUDGE_PANEL: JudgePanel = raw as unknown as JudgePanel;

export const PRIMARY_JUDGES = JUDGE_PANEL.judges.filter(
  (j) => j.seat === "primary",
);

export const STANDBY_JUDGES = JUDGE_PANEL.judges.filter(
  (j) => j.seat === "standby",
);

export function judgeById(id: string) {
  return JUDGE_PANEL.judges.find((j) => j.judge_id === id);
}
