"use client";

import { Pencil } from "lucide-react";
import { useState } from "react";

import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { FileField } from "@/components/ui/file-field";
import { FormDialog } from "@/components/ui/form-dialog";
import { MoneyField } from "@/components/ui/money-field";
import { TextField } from "@/components/ui/text-field";
import { ACCEPTED_ENDINGS } from "@/features/files/accepted-files";
import { ListOptionSelect } from "@/features/lists/list-option-select";
import { LocationSearch } from "@/features/locations/location-search";
import { PaymentMethodSelect } from "@/features/payment-methods/payment-method-select";
import { ApiError } from "@/lib/api/api-error";
import type { Expense, ExpenseKind, PaymentMethod } from "@/lib/api/generated";
import { today } from "@/lib/format/date";
import { useFormState } from "@/lib/use-form-state";

import { EXPENSE_TYPES } from "./expense-kinds";
import { useSaveExpense } from "./use-save-expense";

interface ExpenseDialogProps {
  kind: ExpenseKind;
  /** The expense to change. Leave out to add one. */
  expense?: Expense;
  onClose: () => void;
}

/** Adds or changes an expense. */
export function ExpenseDialog({ kind, expense, onClose }: ExpenseDialogProps) {
  const save = useSaveExpense(expense?.id);
  const [values, setValue] = useFormState({
    location_id: expense?.location_id ?? null,
    type_id: expense?.type_id ?? "",
    spent_on: expense?.spent_on ?? today(),
    description: expense?.description ?? "",
    amount: (expense?.amount ?? null) as number | null,
    currency: expense?.currency ?? "INR",
    paid_to: expense?.paid_to ?? "",
    method: expense?.method ?? ("upi" as PaymentMethod),
    reference: expense?.reference ?? "",
  });
  const [locationName, setLocationName] = useState(
    expense?.location_name ?? "",
  );
  const [files, setFiles] = useState<File[]>([]);
  const error = save.error ? ApiError.from(save.error) : null;
  const isOnlyFiles = save.isSaved && !expense;

  function submit() {
    save.mutate(
      {
        input: { ...values, kind, amount: values.amount ?? 0 },
        files: files.map((file) => ({ file, meaning: "payment_proof" })),
      },
      { onSuccess: onClose },
    );
  }

  return (
    <FormDialog
      title={expense ? "Edit expense" : "New expense"}
      submitLabel={
        isOnlyFiles ? "Add the files" : expense ? "Save changes" : "Add expense"
      }
      isBusy={save.isPending}
      isIncomplete={kind === "location" && !values.location_id}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      {isOnlyFiles ? (
        <Alert tone="good">
          The expense is saved. Only its files are missing. You can also add
          them later on its page.
        </Alert>
      ) : (
        <>
          {kind === "location" &&
            (values.location_id ? (
              <div className="flex flex-wrap items-center justify-between gap-3">
                <span>
                  Location: <strong>{locationName}</strong>
                </span>
                <Button
                  icon={Pencil}
                  onClick={() => setValue("location_id", null)}
                >
                  Change
                </Button>
              </div>
            ) : (
              <LocationSearch
                onPick={(id, name) => {
                  setValue("location_id", id);
                  setLocationName(name);
                }}
              />
            ))}
          <ListOptionSelect
            list={EXPENSE_TYPES[kind]}
            label="Type"
            required
            error={error?.fields.type_id}
            value={values.type_id}
            onChange={(id) => setValue("type_id", id ?? "")}
          />
          <TextField
            label="Description"
            required
            error={error?.fields.description}
            value={values.description}
            onChange={(text) => setValue("description", text)}
          />
          <div className="grid gap-4 sm:grid-cols-2">
            <MoneyField
              label="Amount, with tax"
              required
              error={error?.fields.amount}
              value={values.amount}
              onChange={(amount) => setValue("amount", amount)}
            />
            <TextField
              label="Currency"
              required
              maxLength={3}
              error={error?.fields.currency}
              value={values.currency}
              onChange={(code) => setValue("currency", code)}
            />
            <TextField
              label="Date"
              type="date"
              required
              error={error?.fields.spent_on}
              value={values.spent_on}
              onChange={(day) => setValue("spent_on", day)}
            />
            <PaymentMethodSelect
              value={values.method}
              onChange={(method) => setValue("method", method)}
            />
            <TextField
              label="Paid to"
              error={error?.fields.paid_to}
              value={values.paid_to}
              onChange={(text) => setValue("paid_to", text)}
            />
            <TextField
              label="Reference"
              error={error?.fields.reference}
              value={values.reference}
              onChange={(text) => setValue("reference", text)}
            />
          </div>
        </>
      )}
      {!expense && (
        <FileField
          label="Screenshot or receipt"
          hint="You can choose several."
          accept={ACCEPTED_ENDINGS}
          multiple
          disabled={save.isPending}
          onPick={setFiles}
        />
      )}
    </FormDialog>
  );
}
