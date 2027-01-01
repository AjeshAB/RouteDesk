import type { ListKey } from "@/lib/api/generated";

/** What each list is called and used for. */
export const LIST_NAMES: Record<
  ListKey,
  { title: string; description: string }
> = {
  link_role: {
    title: "Link roles",
    description: "What a link is for at its location, such as Primary.",
  },
  connection_type: {
    title: "Connection types",
    description: "How a link reaches the location.",
  },
  equipment_type: {
    title: "Equipment types",
    description: "Devices that belong to a link.",
  },
  charge_type: {
    title: "Charge types",
    description: "What customers pay for, and what ISPs charge.",
  },
  file_type: {
    title: "File types",
    description: "What an uploaded file is, such as Contract.",
  },
  office_expense_type: {
    title: "Types of office expenses",
    description: "What the office spends money on, such as Rent.",
  },
  location_expense_type: {
    title: "Types of location expenses",
    description: "One-off payments for a location, such as Cabling.",
  },
  location_type: {
    title: "Location types",
    description: "Kinds of sites.",
  },
  product: {
    title: "Products",
    description: "What a customer buys for a location.",
  },
};
