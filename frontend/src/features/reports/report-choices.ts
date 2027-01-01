import type { DateBasis, EntryKind, ReportGrouping } from "@/lib/api/generated";

/** The days that can decide what is in a report. */
export const BASES: { value: DateBasis; label: string; hint: string }[] = [
  {
    value: "due",
    label: "Due date",
    hint: "Everything that fell due in this time, paid or not.",
  },
  {
    value: "paid",
    label: "Payment date",
    hint: "Only what was paid in this time. An invoice counts once it is paid in full.",
  },
  {
    value: "activation",
    label: "Activation date",
    hint: "Everything for links that went live in this time.",
  },
  {
    value: "commencement",
    label: "Commencement date",
    hint: "Everything for prices and costs that started in this time.",
  },
];

/** What a report can be added up by. */
export const GROUPINGS: { value: ReportGrouping; label: string }[] = [
  { value: "project", label: "Project" },
  { value: "location", label: "Location" },
  { value: "isp", label: "ISP" },
  { value: "month", label: "Month" },
];

/** What each kind of entry is called. */
export const ENTRY_KINDS: Record<EntryKind, string> = {
  invoice: "Invoice",
  credit_note: "Credit note",
  isp_payment: "ISP payment",
  isp_due: "ISP payment due",
  isp_refund: "ISP refund",
  location_expense: "Location expense",
  office_expense: "Office expense",
};
