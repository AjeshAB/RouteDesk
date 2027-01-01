import type { Details, Field } from "@/lib/api/generated";

/** How many of these fields hold a value. "No" and 0 are values. */
export function countFilled(fields: Field[], details: Details): number {
  return fields.filter(({ key }) => {
    const value = details[key];
    return value !== undefined && value !== null && value !== "";
  }).length;
}
