import { unwrap } from "@/lib/api/client";
import {
  createCustomField,
  updateCustomField,
  type CustomFieldInput,
  type FieldType,
  type RecordKind,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a field to a kind of record, or changes the one with this id. */
export function useSaveCustomField(record: RecordKind, id?: string | null) {
  return useChange(
    ({ type, field }: { type: FieldType; field: CustomFieldInput }) =>
      unwrap(
        id
          ? updateCustomField({ path: { id }, body: field })
          : createCustomField({ body: { record, type, field } }),
      ),
  );
}
