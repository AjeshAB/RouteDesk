"use client";

import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";

import { useCountries } from "./use-countries";

/** The parts of an address. */
export interface Address {
  address?: string | null;
  city?: string | null;
  postal_code?: string | null;
  region_code?: string | null;
  country_code: string;
}

interface AddressFieldsProps {
  value: Address;
  errors?: Record<string, string>;
  onChange: <Name extends keyof Address>(
    name: Name,
    value: Address[Name],
  ) => void;
}

/** Inputs for an address. The states follow the country. */
export function AddressFields({
  value,
  errors = {},
  onChange,
}: AddressFieldsProps) {
  const countries = useCountries().data ?? [];
  const country = countries.find((item) => item.code === value.country_code);
  return (
    <>
      <TextAreaField
        label="Address"
        error={errors.address}
        value={value.address}
        onChange={(text) => onChange("address", text)}
      />
      <TextField
        label="City"
        error={errors.city}
        value={value.city}
        onChange={(text) => onChange("city", text)}
      />
      <SelectField
        label="State"
        error={errors.region_code}
        emptyLabel="Not filled in"
        options={(country?.regions ?? []).map((region) => ({
          value: region.code,
          label: region.name,
        }))}
        value={value.region_code}
        onChange={(code) => onChange("region_code", code || null)}
      />
      <TextField
        label="Postal code"
        error={errors.postal_code}
        value={value.postal_code}
        onChange={(text) => onChange("postal_code", text)}
      />
      <SelectField
        label="Country"
        error={errors.country_code}
        options={countries.map((item) => ({
          value: item.code,
          label: item.name,
        }))}
        value={value.country_code}
        onChange={(code) => {
          onChange("country_code", code);
          // A state of the old country would not fit the new one.
          onChange("region_code", null);
        }}
      />
    </>
  );
}
