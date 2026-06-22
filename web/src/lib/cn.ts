import { type ClassValue, clsx } from "clsx";
import { twMerge } from "tailwind-merge";

/**
 * `cn` merges clsx (conditional class joining) with tailwind-merge
 * (resolves conflicting Tailwind utilities so later classes win).
 * Use for every component composition.
 */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
