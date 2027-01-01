import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  listFields,
  type RecordFieldGroup,
  type RecordKind,
} from "@/lib/api/generated";

/** The optional details of every kind of record, as the backend describes them. */
export function useAllFields() {
  return useQuery({
    queryKey: ["fields"],
    queryFn: () => unwrap(listFields()),
    // Changes only when somebody edits the settings, which reloads it.
    staleTime: Infinity,
  });
}

/** The details that forms and pages of one kind of record show, by heading. */
export function useRecordFields(
  record: RecordKind,
  /** Keys that this one record is not asked for. */
  hiddenKeys: string[] = [],
): RecordFieldGroup[] {
  const fields = useAllFields();
  const groups = fields.data?.find((item) => item.record === record)?.groups;
  return (groups ?? [])
    .map((group) => ({
      ...group,
      fields: group.fields.filter(
        (field) => field.rule.is_shown && !hiddenKeys.includes(field.key),
      ),
    }))
    .filter((group) => group.fields.length > 0);
}
