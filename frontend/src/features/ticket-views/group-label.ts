import type { Ticket, TicketField } from "@/lib/api/generated";

import type { FieldChoice } from "./use-field-choices";

/** What tickets without a value are called, by field. */
const NO_VALUE: Record<string, string> = {
  team: "No team",
  assignees: "Nobody",
  tags: "No tags",
  project: "No project",
  isp: "No ISP",
  link_stage: "No link",
};

/** The heading of a group. An empty `value` stands for tickets without one. */
export function groupLabel(
  field: Pick<TicketField, "key">,
  value: string,
  choices: FieldChoice[],
  tickets: Ticket[] = [],
): string {
  if (!value) return NO_VALUE[field.key] ?? "Not filled in";
  const choice = choices.find((item) => item.value === value);
  if (choice) return choice.label;
  // Someone who left is not among the choices, but their tickets know the name.
  const person =
    field.key === "assignees" &&
    tickets
      .flatMap((ticket) => ticket.assignees)
      .find(({ id }) => id === value);
  return person ? person.full_name : value;
}
