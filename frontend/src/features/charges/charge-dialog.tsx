"use client";

import { FormDialog } from "@/components/ui/form-dialog";
import { MoneyField } from "@/components/ui/money-field";
import { TextField } from "@/components/ui/text-field";
import { ListOptionSelect } from "@/features/lists/list-option-select";
import { TaxCategorySelect } from "@/features/tax-categories/tax-category-select";
import { ApiError } from "@/lib/api/api-error";
import type {
  Charge,
  ChargeInput,
  ChargeOwner,
  ChargeSide,
} from "@/lib/api/generated";
import { today } from "@/lib/format/date";
import { toNumber } from "@/lib/format/to-number";
import { useFormState } from "@/lib/use-form-state";

import { CycleFields } from "./cycle-fields";
import { useSaveCharge } from "./use-save-charge";

interface ChargeDialogProps {
  owner: ChargeOwner;
  side: ChargeSide;
  /** The charge to change. Leave out to add one. */
  charge?: Charge;
  onClose: () => void;
}

/** One price: what it is for, how much, and how often. */
export function ChargeDialog({
  owner,
  side,
  charge,
  onClose,
}: ChargeDialogProps) {
  const save = useSaveCharge(owner, charge?.id);
  const [values, setValue] = useFormState<
    Omit<ChargeInput, "amount"> & { amount: number | null }
  >(
    charge ?? {
      side,
      type_id: "",
      currency: "INR",
      amount: null,
      quantity: 1,
      cycle: {
        unit: "month",
        price_every: 1,
        bill_every: 1,
        timing: "advance",
      },
      starts_on: today(),
    },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  const isCustomer = side === "customer";
  const noun = isCustomer ? "price" : "cost";

  function submit() {
    const { amount } = values;
    if (amount === null) return;
    save.mutate({ ...values, amount }, { onSuccess: onClose });
  }

  return (
    <FormDialog
      title={charge ? `Edit ${noun}` : `New ${noun}`}
      submitLabel={charge ? "Save changes" : `Add ${noun}`}
      isBusy={save.isPending}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <ListOptionSelect
        list="charge_type"
        label="Type"
        required
        error={error?.fields.type_id}
        value={values.type_id}
        onChange={(id) => setValue("type_id", id ?? "")}
      />
      <TextField
        label="Description"
        hint={
          isCustomer
            ? "Printed on invoices. Leave empty to print the type."
            : undefined
        }
        error={error?.fields.description}
        value={values.description}
        onChange={(text) => setValue("description", text)}
      />
      <div className="grid grid-cols-[2fr_1fr] gap-3">
        <MoneyField
          label="Amount before tax"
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
      </div>
      <div className="grid grid-cols-2 gap-3">
        <TextField
          label="Quantity"
          type="number"
          min={1}
          required
          error={error?.fields.quantity}
          value={values.quantity}
          onChange={(text) => setValue("quantity", toNumber(text) ?? 0)}
        />
        <TextField
          label="Discount (%)"
          type="number"
          min={0}
          max={100}
          step={0.01}
          error={error?.fields.discount_bp}
          value={(values.discount_bp ?? 0) / 100}
          onChange={(text) =>
            setValue("discount_bp", Math.round((toNumber(text) ?? 0) * 100))
          }
        />
      </div>
      <CycleFields
        value={values.cycle}
        errors={error?.fields}
        onChange={(cycle) => setValue("cycle", cycle)}
      />
      <div className="grid grid-cols-2 gap-3">
        <TextField
          label={values.cycle.unit === "once" ? "Date" : "First day"}
          type="date"
          required
          error={error?.fields.starts_on}
          value={values.starts_on}
          onChange={(day) => setValue("starts_on", day)}
        />
        {values.cycle.unit !== "once" && (
          <TextField
            label="Last day"
            hint="Leave empty if it goes on."
            type="date"
            error={error?.fields.ends_on}
            value={values.ends_on}
            onChange={(day) => setValue("ends_on", day || null)}
          />
        )}
      </div>
      {isCustomer && (
        <TaxCategorySelect
          required
          error={error?.fields.tax_category_id}
          value={values.tax_category_id}
          onChange={(id) => setValue("tax_category_id", id)}
        />
      )}
    </FormDialog>
  );
}
