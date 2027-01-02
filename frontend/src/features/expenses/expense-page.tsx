"use client";

import { Pencil } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { MoreMenu } from "@/components/ui/more-menu";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FactList } from "@/components/ui/fact-list";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { SectionTabs } from "@/components/ui/section-tabs";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { FilesPanel } from "@/features/files/files-panel";
import { HistoryPanel } from "@/features/history/history-panel";
import { PAYMENT_METHODS } from "@/features/payment-methods/payment-methods";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";

import { ExpenseDialog } from "./expense-dialog";
import { useExpenseAccess } from "./expense-kinds";
import { useDeleteExpense } from "./use-delete-expense";
import { useExpense } from "./use-expense";

/** Page body for one expense. */
export function ExpensePage({ id }: { id: string }) {
  const router = useRouter();
  const { data: expense, error } = useExpense(id);
  const removal = useDeleteExpense(id);
  const may = useExpenseAccess();
  const canOpenLocation = useCan("locations.view");
  const [isEditing, setIsEditing] = useState(false);
  if (!expense) return error ? <ErrorAlert error={error} /> : <Loading />;

  const { kind } = expense;
  const canEdit = may(kind, "edit");
  const amount = formatMoney(expense.amount, expense.currency);
  return (
    <>
      <PageHeader
        title={expense.description}
        description={`${kind === "office" ? "Office" : "Location"} expense of ${amount}`}
        actions={
          <>
            <MoreMenu
              label="More for this expense"
              deletion={
                may(kind, "delete") && {
                  noun: "expense",
                  name: expense.description,
                  removal,
                  onDeleted: () =>
                    router.push(`/operations/expenses?kind=${kind}`),
                  children: "Its files are removed too.",
                }
              }
            />
            {canEdit && (
              <Button
                icon={Pencil}
                look="primary"
                onClick={() => setIsEditing(true)}
              >
                Edit
              </Button>
            )}
          </>
        }
      />
      <Panel>
        <FactList
          facts={[
            { label: "Amount, with tax", value: amount },
            { label: "Date", value: formatDate(expense.spent_on) },
            { label: "Type", value: expense.type_name },
            {
              label: "Location",
              value:
                canOpenLocation && expense.location_id ? (
                  <TextLink
                    href={`/operations/locations/${expense.location_id}`}
                  >
                    {expense.location_name}
                  </TextLink>
                ) : (
                  expense.location_name
                ),
            },
            { label: "Project", value: expense.project_name },
            { label: "Paid to", value: expense.paid_to },
            { label: "Paid by", value: PAYMENT_METHODS[expense.method] },
            { label: "Reference", value: expense.reference },
            { label: "Added by", value: expense.created_by_name },
          ]}
        />
      </Panel>
      <SectionTabs
        label="Parts of this expense"
        sections={[
          {
            key: "files",
            label: "Files",
            content: (
              <FilesPanel
                owner={{ kind: "expense", id }}
                canEdit={canEdit}
                canAdd={canEdit || may(kind, "create")}
              />
            ),
          },
          {
            key: "history",
            label: "History",
            content: <HistoryPanel entityType="expense" id={id} />,
          },
        ]}
      />

      {isEditing && (
        <ExpenseDialog
          kind={kind}
          expense={expense}
          onClose={() => setIsEditing(false)}
        />
      )}
    </>
  );
}
