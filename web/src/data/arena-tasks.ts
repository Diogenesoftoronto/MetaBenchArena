/**
 * Arena task fixture loader.
 *
 * Imports all 50 held-out arena tasks from
 * `benchbench/fixtures/arena-tasks/task-*.json` via Vite's
 * `import.meta.glob` so adding tasks to the Rust workspace automatically
 * shows up on the website without code changes here.
 */

import type { ArenaTask } from "@/types/bench-arena";

const MODULES = import.meta.glob("@bench/fixtures/arena-tasks/*.json", {
  eager: true,
  import: "default",
}) as Record<string, ArenaTask>;

const TASKS: ArenaTask[] = Object.entries(MODULES)
  .map(([path, value]) => ({
    path,
    task: value,
  }))
  .sort(([a], [b]) => a.localeCompare(b, "en", { numeric: true }))
  .map((x) => x.task);

export const ARENA_TASKS: readonly ArenaTask[] = TASKS;

export function arenaTaskById(id: string): ArenaTask | undefined {
  return TASKS.find((t) => t.id === id);
}

export function arenaTasksByDifficulty(): Record<string, ArenaTask[]> {
  const result: Record<string, ArenaTask[]> = {};
  for (const task of TASKS) {
    const k = task.difficulty;
    (result[k] ??= []).push(task);
  }
  return result;
}

export function arenaTasksByTag(): Record<string, ArenaTask[]> {
  const result: Record<string, ArenaTask[]> = {};
  for (const task of TASKS) {
    for (const t of task.tags ?? []) {
      (result[t] ??= []).push(task);
    }
  }
  return result;
}
