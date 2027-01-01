import type { FieldType } from "@/lib/api/generated";

/** What each type of field is called. */
export const FIELD_TYPES: Record<FieldType, string> = {
  text: "Text",
  long_text: "Long text",
  number: "Number",
  date: "Date",
  choice: "Choice from a list",
  yes_no: "Yes or no",
};
