"use client";

import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { DetailsForm } from "@/features/fields/details-form";
import { AddressFields } from "@/features/places/address-fields";
import { DEFAULT_COUNTRY } from "@/features/places/default-country";
import { useCountries } from "@/features/places/use-countries";
import { ApiError } from "@/lib/api/api-error";
import type { BillingProfile, BillingProfileInput } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { BillingRulesFields } from "./billing-rules-fields";
import { useSaveBillingProfile } from "./use-save-billing-profile";

/** Who invoices are addressed to. */
export function BillingProfileDialog({
  projectId,
  profile,
  onClose,
}: {
  projectId: string;
  /** The profile to change. Leave out to add one. */
  profile?: BillingProfile;
  onClose: () => void;
}) {
  const save = useSaveBillingProfile(projectId, profile?.id);
  const [values, setValue] = useFormState<BillingProfileInput>(
    profile ?? { legal_name: "", country_code: DEFAULT_COUNTRY },
  );
  const [emails, setEmails] = useFormState({
    text: profile?.invoice_emails.join(", ") ?? "",
  });
  const country = useCountries().data?.find(
    (item) => item.code === values.country_code,
  );
  const error = save.error ? ApiError.from(save.error) : null;

  function submit() {
    const invoice_emails = emails.text
      .split(/[\s,;]+/)
      .filter((email) => email !== "");
    save.mutate({ ...values, invoice_emails }, { onSuccess: onClose });
  }

  return (
    <FormDialog
      title={profile ? `Edit ${profile.legal_name}` : "New billing profile"}
      submitLabel={profile ? "Save changes" : "Add billing profile"}
      isBusy={save.isPending}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <TextField
        label="Legal name"
        hint="As it should appear on invoices."
        required
        error={error?.fields.legal_name}
        value={values.legal_name}
        onChange={(name) => setValue("legal_name", name)}
      />
      <TextField
        label={country?.tax_number_label ?? "Tax number"}
        error={error?.fields.tax_number}
        value={values.tax_number}
        onChange={(number) => setValue("tax_number", number)}
      />
      <TextField
        label="Invoice emails"
        hint="Separate several addresses with commas."
        error={error?.fields.invoice_emails}
        value={emails.text}
        onChange={(text) => setEmails("text", text)}
      />
      <AddressFields
        value={values}
        errors={error?.fields}
        onChange={(name, value) => {
          setValue(name, value as BillingProfileInput[typeof name]);
          // The currency follows the country unless someone sets it.
          if (name === "country_code") setValue("currency", null);
        }}
      />
      <BillingRulesFields
        value={values.rules ?? {}}
        errors={error?.fields}
        onChange={(rules) => setValue("rules", rules)}
      />
      <DetailsForm
        record="billing_profile"
        value={values.details ?? {}}
        errors={error?.fields}
        onChange={(details) => setValue("details", details)}
      />
    </FormDialog>
  );
}
