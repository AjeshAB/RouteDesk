import type { TicketTarget } from "@/lib/api/generated";
import { formatSpan } from "@/lib/format/span";

/** Says which tickets a target is for: "Acme, Link down, High". */
export function describeScope(
  target: Pick<TicketTarget, "project_name" | "type_name" | "priority_name">,
): string {
  const scope = [target.project_name, target.type_name, target.priority_name];
  return scope.filter(Boolean).join(", ") || "All other tickets";
}

/** Says what a target promises: "First reply in 1 h, done in 9 h". */
export function describePromise(
  target: Pick<TicketTarget, "first_reply_minutes" | "resolution_minutes">,
): string {
  const { first_reply_minutes: reply, resolution_minutes: done } = target;
  const parts = [
    reply && `first reply in ${formatSpan(reply)}`,
    done && `done in ${formatSpan(done)}`,
  ];
  const text = parts.filter(Boolean).join(", ");
  return text.charAt(0).toUpperCase() + text.slice(1);
}
