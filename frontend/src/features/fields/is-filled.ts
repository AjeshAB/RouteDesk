import type { Details, RecordField } from "@/lib/api/generated";

/** Whether a detail holds a value. "No" and 0 are values. */
export function isFilled(
  { key }: Pick<RecordField, "key">,
  details: Details,
): boolean {
  const value = details[key];
  return value !== undefined && value !== null && value !== "";
}
