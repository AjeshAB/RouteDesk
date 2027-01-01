import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { ExpenseList } from "@/features/expenses/expense-list";

export const metadata: Metadata = { title: "Expenses" };

/** What the office spends, and one-off payments for locations. */
export default function ExpensesPage() {
  return (
    <RequirePermission
      anyOf={["office_expenses.view", "location_expenses.view"]}
    >
      <PageHeader
        title="Expenses"
        description="What the office spends, and one-off payments for locations."
      />
      <ExpenseList />
    </RequirePermission>
  );
}
