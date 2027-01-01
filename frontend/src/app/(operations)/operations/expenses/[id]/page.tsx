import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { ExpensePage } from "@/features/expenses/expense-page";

export const metadata: Metadata = { title: "Expense" };

/** Opens one expense. */
export default async function ExpenseDetailPage({
  params,
}: PageProps<"/operations/expenses/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission
      anyOf={["office_expenses.view", "location_expenses.view"]}
    >
      <ExpensePage id={id} />
    </RequirePermission>
  );
}
