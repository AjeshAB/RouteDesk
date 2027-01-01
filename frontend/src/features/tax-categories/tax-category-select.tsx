"use client";

import { SelectField } from "@/components/ui/select-field";

import { useTaxCategories } from "./use-tax-categories";

interface TaxCategorySelectProps {
  error?: string;
  required?: boolean;
  value: string | null | undefined;
  onChange: (id: string | null) => void;
}

/** Chooses how something is taxed. */
export function TaxCategorySelect({
  value,
  onChange,
  ...rest
}: TaxCategorySelectProps) {
  const categories = (useTaxCategories().data ?? []).filter(
    // One that was switched off stays where it was used.
    (category) => category.is_active || category.id === value,
  );
  return (
    <SelectField
      {...rest}
      label="Tax"
      emptyLabel="Choose one"
      options={categories.map((category) => ({
        value: category.id,
        label: category.name,
      }))}
      value={value}
      onChange={(id) => onChange(id || null)}
    />
  );
}
