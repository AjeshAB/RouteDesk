"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { DEFAULT_COUNTRY } from "@/features/places/default-country";
import { useCountries } from "@/features/places/use-countries";
import { ApiError } from "@/lib/api/api-error";
import type {
  PlaceRule,
  TaxCategory,
  TaxCategoryInput,
} from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { useSaveTaxCategory } from "./use-save-tax-category";

/** Name, code and state rule of a tax category. */
export function TaxCategoryDialog({
  category,
  onClose,
}: {
  /** The category to change. Leave out to add one. */
  category?: TaxCategory;
  onClose: () => void;
}) {
  const save = useSaveTaxCategory(category?.id);
  const countries = useCountries().data ?? [];
  const [values, setValue] = useFormState<TaxCategoryInput>(
    category ?? {
      country_code: DEFAULT_COUNTRY,
      name: "",
      place_rule: "site",
      is_active: true,
    },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={category ? `Edit ${category.name}` : "New tax category"}
      submitLabel={category ? "Save changes" : "Add tax category"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <TextField
        label="Name"
        required
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <TextField
        label="Service code"
        hint="SAC or HSN code in India. Printed on invoices."
        error={error?.fields.service_code}
        value={values.service_code}
        onChange={(code) => setValue("service_code", code)}
      />
      <SelectField
        label="Whose state decides which tax applies"
        options={[
          { value: "site", label: "The state of the site" },
          { value: "customer", label: "The state of the customer" },
        ]}
        value={values.place_rule}
        onChange={(rule) => setValue("place_rule", rule as PlaceRule)}
      />
      {!category && (
        <SelectField
          label="Country"
          error={error?.fields.country_code}
          options={countries.map(({ code, name }) => ({
            value: code,
            label: name,
          }))}
          value={values.country_code}
          onChange={(code) => setValue("country_code", code)}
        />
      )}
      <Checkbox
        label="Offer this category"
        description="Unticking hides it from forms. Prices that use it keep it."
        isChecked={values.is_active}
        onChange={(isActive) => setValue("is_active", isActive)}
      />
    </FormDialog>
  );
}
