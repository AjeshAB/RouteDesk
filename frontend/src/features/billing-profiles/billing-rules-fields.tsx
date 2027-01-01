"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { useSellers } from "@/features/sellers/use-sellers";
import type { BillingRules, Grouping, PartPeriod } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";

interface BillingRulesFieldsProps {
  value: BillingRules;
  errors?: Record<string, string>;
  onChange: (rules: BillingRules) => void;
}

/** Days of the month that an invoice can start on. */
const DAYS = Array.from({ length: 28 }, (_, index) => String(index + 1));

/** How a customer is invoiced. */
export function BillingRulesFields({
  value,
  errors = {},
  onChange,
}: BillingRulesFieldsProps) {
  const sellers = useSellers().data ?? [];
  const set = (changes: BillingRules) => onChange({ ...value, ...changes });
  return (
    <fieldset className="border-line flex flex-col gap-4 border-t pt-4">
      <legend className="sr-only">Invoicing</legend>
      <p className="text-lg font-semibold" aria-hidden>
        Invoicing
      </p>
      <SelectField
        label="Periods start on"
        hint="A shorter first period leads up to this day."
        error={errors.invoice_day}
        emptyLabel="The day a charge started"
        options={[
          ...DAYS.map((day) => ({
            value: day,
            label: `Day ${day} of the month`,
          })),
          { value: "31", label: "The last day of the month" },
        ]}
        value={value.invoice_day ? String(value.invoice_day) : ""}
        onChange={(day) => set({ invoice_day: toNumber(day) })}
      />
      <SelectField
        label="Parts of a period"
        options={[
          { value: "by_day", label: "Charge the days that were used" },
          { value: "full", label: "Charge the whole period" },
          { value: "free", label: "Charge nothing" },
        ]}
        value={value.part_period ?? "by_day"}
        onChange={(part) => set({ part_period: part as PartPeriod })}
      />
      <SelectField
        label="Put on one invoice"
        options={[
          { value: "profile", label: "Everything for this billing profile" },
          { value: "location", label: "Everything for one location" },
          { value: "link", label: "Everything for one link" },
        ]}
        value={value.grouping ?? "profile"}
        onChange={(grouping) => set({ grouping: grouping as Grouping })}
      />
      <TextField
        label="Days to pay"
        type="number"
        min={0}
        max={365}
        required
        error={errors.due_days}
        value={value.due_days ?? 15}
        onChange={(text) => set({ due_days: toNumber(text) ?? 0 })}
      />
      {sellers.length > 1 && (
        <SelectField
          label="Invoices come from"
          error={errors.seller_id}
          emptyLabel="The default company"
          options={sellers.map((seller) => ({
            value: seller.id,
            label: [seller.legal_name, seller.tax_number]
              .filter(Boolean)
              .join(", "),
          }))}
          value={value.seller_id}
          onChange={(id) => set({ seller_id: id || null })}
        />
      )}
      <Checkbox
        label="Issue invoices without asking"
        description="Otherwise each one waits as a draft until someone approves it."
        isChecked={value.is_auto_issue ?? false}
        onChange={(isAuto) => set({ is_auto_issue: isAuto })}
      />
      <Checkbox
        label="Special economic zone or export"
        description="Invoices then have no tax. Tick this only if you have the paperwork for it."
        isChecked={value.is_zero_rated ?? false}
        onChange={(isZero) => set({ is_zero_rated: isZero })}
      />
      <Checkbox
        label="Default for this project"
        description="Used for everything whose location has no billing profile of its own."
        isChecked={value.is_default ?? false}
        onChange={(isDefault) => set({ is_default: isDefault })}
      />
    </fieldset>
  );
}
