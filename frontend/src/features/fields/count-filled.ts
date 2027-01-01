import type { Details, RecordField } from "@/lib/api/generated";

import { isFilled } from "./is-filled";

/** How many of these fields hold a value. "No" and 0 are values. */
export function countFilled(fields: RecordField[], details: Details): number {
  return fields.filter((field) => isFilled(field, details)).length;
}
