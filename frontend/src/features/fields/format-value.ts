import type { RecordField } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";

/** Writes the value of a detail the way people read it. */
export function formatValue(
  field: Pick<RecordField, "type" | "unit">,
  value: unknown,
): string {
  if (value === undefined || value === null || value === "") return "";
  switch (field.type) {
    case "yes_no":
      return value ? "Yes" : "No";
    case "date":
      return formatDate(String(value));
    default:
      return field.unit ? `${String(value)} ${field.unit}` : String(value);
  }
}
