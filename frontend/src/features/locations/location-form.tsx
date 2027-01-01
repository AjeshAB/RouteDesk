"use client";

import { FormFooter } from "@/components/ui/form-footer";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { useBillingProfiles } from "@/features/billing-profiles/use-billing-profiles";
import { DetailsForm } from "@/features/fields/details-form";
import { ListOptionSelect } from "@/features/lists/list-option-select";
import { AddressFields } from "@/features/places/address-fields";
import { ApiError } from "@/lib/api/api-error";
import type { LocationInput, LocationStatus } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";
import { useFormState } from "@/lib/use-form-state";

import { LOCATION_STATUSES } from "./location-status";

interface LocationFormProps {
  initial: LocationInput;
  /** The project it belongs to, whose billing profiles can be chosen. */
  projectId: string;
  submitLabel: string;
  cancelHref: string;
  isBusy: boolean;
  error: unknown;
  onSubmit: (location: LocationInput) => void;
}

/** Name, address and details of a location. */
export function LocationForm({
  initial,
  projectId,
  submitLabel,
  cancelHref,
  isBusy,
  error: rawError,
  onSubmit,
}: LocationFormProps) {
  const [values, setValue] = useFormState(initial);
  const profiles = useBillingProfiles(projectId);
  const error = rawError ? ApiError.from(rawError) : null;
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit(values);
      }}
      className="flex flex-col gap-4"
    >
      <Panel title="Location">
        <div className="grid gap-4 md:grid-cols-2">
          <TextField
            label="Name"
            hint="For example: Kochi branch."
            required
            error={error?.fields.name}
            value={values.name}
            onChange={(name) => setValue("name", name)}
          />
          <SelectField
            label="Status"
            options={LOCATION_STATUSES}
            value={values.status}
            onChange={(status) => setValue("status", status as LocationStatus)}
          />
          <ListOptionSelect
            list="location_type"
            label="Type"
            error={error?.fields.type_id}
            value={values.type_id}
            onChange={(id) => setValue("type_id", id)}
          />
          <ListOptionSelect
            list="product"
            label="Product"
            error={error?.fields.product_id}
            value={values.product_id}
            onChange={(id) => setValue("product_id", id)}
          />
          <SelectField
            label="Billing profile"
            hint="Who invoices for this location are addressed to."
            error={error?.fields.billing_profile_id}
            emptyLabel="Not filled in"
            options={(profiles.data ?? []).map((profile) => ({
              value: profile.id,
              label: profile.legal_name,
            }))}
            value={values.billing_profile_id}
            onChange={(id) => setValue("billing_profile_id", id || null)}
          />
        </div>
      </Panel>
      <Panel title="Address">
        <div className="grid gap-4 md:grid-cols-2">
          <AddressFields
            value={values}
            errors={error?.fields}
            onChange={(name, value) =>
              setValue(name, value as LocationInput[typeof name])
            }
          />
          <TextField
            label="Latitude"
            hint="Used to show the location on a map later."
            type="number"
            step="any"
            error={error?.fields.latitude}
            value={values.latitude}
            onChange={(text) => setValue("latitude", toNumber(text))}
          />
          <TextField
            label="Longitude"
            type="number"
            step="any"
            error={error?.fields.longitude}
            value={values.longitude}
            onChange={(text) => setValue("longitude", toNumber(text))}
          />
        </div>
      </Panel>
      <DetailsForm
        record="location"
        value={values.details ?? {}}
        errors={error?.fields}
        onChange={(details) => setValue("details", details)}
      />
      <FormFooter
        submitLabel={submitLabel}
        cancelHref={cancelHref}
        isBusy={isBusy}
        error={error}
      />
    </form>
  );
}
