import { useCurrentUser } from "@/features/auth/current-user-provider";
import type { ExpenseKind, ListKey } from "@/lib/api/generated";
import { can, type Permission } from "@/lib/auth/permissions";

/** Permission modules of the two kinds, which are given out apart. */
const MODULES: Record<ExpenseKind, string> = {
  office: "office_expenses",
  location: "location_expenses",
};

/** What each kind is called. */
export const EXPENSE_KINDS: { value: ExpenseKind; label: string }[] = [
  { value: "office", label: "Office" },
  { value: "location", label: "Locations" },
];

/** The editable list with the types of each kind. */
export const EXPENSE_TYPES: Record<ExpenseKind, ListKey> = {
  office: "office_expense_type",
  location: "location_expense_type",
};

/** What the signed-in person may do with expenses of a kind. */
export function useExpenseAccess() {
  const user = useCurrentUser();
  return (
    kind: ExpenseKind,
    action: "view" | "create" | "edit" | "delete",
  ): boolean => can(user, `${MODULES[kind]}.${action}` as Permission);
}
