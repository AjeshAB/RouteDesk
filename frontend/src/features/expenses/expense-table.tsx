import { Paperclip } from "lucide-react";

import { DataTable, type Column } from "@/components/ui/data-table";
import { TextLink } from "@/components/ui/text-link";
import { PAYMENT_METHODS } from "@/features/payment-methods/payment-methods";
import type { Expense, ExpenseKind } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";
import { plural } from "@/lib/format/plural";

/** Expenses of one kind. */
export function ExpenseTable({
  kind,
  expenses,
  emptyMessage,
}: {
  kind: ExpenseKind;
  expenses: Expense[];
  emptyMessage: string;
}) {
  const columns: Column<Expense>[] = [
    {
      header: "Description",
      render: (expense) => (
        <>
          <TextLink href={`/operations/expenses/${expense.id}`}>
            {expense.description}
          </TextLink>
          {expense.paid_to && (
            <span className="text-ink-muted block text-sm">
              Paid to {expense.paid_to}
            </span>
          )}
        </>
      ),
    },
    ...(kind === "location"
      ? [
          {
            header: "Location",
            render: (expense: Expense) => (
              <>
                {expense.location_name}
                <span className="text-ink-muted block text-sm">
                  {expense.project_name}
                </span>
              </>
            ),
          },
        ]
      : []),
    { header: "Type", render: (expense) => expense.type_name },
    { header: "Date", render: (expense) => formatDate(expense.spent_on) },
    { header: "Paid by", render: (expense) => PAYMENT_METHODS[expense.method] },
    {
      header: "Amount",
      render: (expense) => formatMoney(expense.amount, expense.currency),
    },
    {
      header: "Files",
      render: (expense) =>
        expense.file_count > 0 ? (
          <span className="flex items-center gap-1">
            <Paperclip size={16} aria-hidden />
            {plural(expense.file_count, "file")}
          </span>
        ) : (
          <span className="text-ink-muted">None</span>
        ),
    },
  ];
  return (
    <DataTable
      caption="Expenses"
      columns={columns}
      rows={expenses}
      rowKey={(expense) => expense.id}
      emptyMessage={emptyMessage}
    />
  );
}
