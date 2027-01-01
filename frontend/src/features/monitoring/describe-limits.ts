import type { Limits } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

/** Says when a link counts as down and as weak. */
export function describeLimits(limits: Limits): string {
  const weak = [
    limits.latency_ms != null && `answers take over ${limits.latency_ms} ms`,
    limits.loss_percent != null &&
      `${limits.loss_percent}% or more of the pings are lost`,
  ].filter(Boolean);
  const down = `Down after ${plural(limits.down_after, "check")} without an answer.`;
  if (weak.length === 0) return down;
  return `${down} Weak when ${weak.join(" or ")} in ${plural(limits.weak_after, "check")} in a row.`;
}
