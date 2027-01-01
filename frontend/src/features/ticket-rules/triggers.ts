import type {
  RuleField,
  RuleTrigger,
  TicketRuleInput,
} from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

/** What can start a rule. */
export const TRIGGERS: Record<RuleTrigger, string> = {
  created: "A ticket is raised",
  changed: "A ticket changes",
  customer_replied: "The customer replies",
  silent: "Nothing happens for some time",
  due_soon: "A time target is nearly missed",
  late: "A time target is missed",
};

/** What can change about a ticket, for rules that only look at some of it. */
export const RULE_FIELDS: { id: RuleField; name: string }[] = [
  { id: "status", name: "Status" },
  { id: "priority", name: "Priority" },
  { id: "type", name: "Type" },
  { id: "team", name: "Team" },
  { id: "assignees", name: "Assigned to" },
];

/** Says when a rule acts, such as "Nothing happens for 24 hours". */
export function describeTrigger(
  rule: Pick<TicketRuleInput, "trigger" | "changed_fields" | "after_hours">,
): string {
  if (rule.trigger === "silent") {
    return `Nothing happens for ${plural(rule.after_hours ?? 0, "hour")}`;
  }
  const names = RULE_FIELDS.filter(({ id }) =>
    rule.changed_fields?.includes(id),
  ).map(({ name }) => name.toLowerCase());
  return rule.trigger === "changed" && names.length > 0
    ? `A ticket changes: ${names.join(", ")}`
    : TRIGGERS[rule.trigger];
}
