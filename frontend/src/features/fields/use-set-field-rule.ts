import { unwrap } from "@/lib/api/client";
import {
  setFieldRule,
  type FieldRule,
  type RecordKind,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Shows, hides or requires a built-in field. */
export function useSetFieldRule(record: RecordKind, key: string) {
  return useChange((rule: FieldRule) =>
    unwrap(setFieldRule({ path: { record, key }, body: rule })),
  );
}
