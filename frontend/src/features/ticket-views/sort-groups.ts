import type { TicketGroup } from "@/lib/api/generated";

import type { FieldChoice } from "./use-field-choices";

/**
 * Puts groups in the order of the field's choices. Those without a value come
 * first, because they need attention, and unknown values last.
 */
export function sortGroups(
  groups: TicketGroup[],
  choices: FieldChoice[],
): TicketGroup[] {
  const place = ({ value }: TicketGroup) => {
    if (!value) return -1;
    const index = choices.findIndex((choice) => choice.value === value);
    return index < 0 ? choices.length : index;
  };
  return [...groups].sort((a, b) => place(a) - place(b));
}
