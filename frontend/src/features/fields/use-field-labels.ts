import type { RecordKind } from "@/lib/api/generated";

import { useAllFields } from "./use-record-fields";

/** Names of optional details by key, of one kind of record or of all. */
export function useFieldLabels(record?: RecordKind): Record<string, string> {
  return Object.fromEntries(
    (useAllFields().data ?? [])
      .filter((item) => !record || item.record === record)
      .flatMap((item) => item.groups)
      .flatMap((group) => group.fields)
      .map((field) => [field.key, field.label]),
  );
}
