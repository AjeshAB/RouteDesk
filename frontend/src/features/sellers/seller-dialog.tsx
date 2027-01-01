"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { AddressFields } from "@/features/places/address-fields";
import { DEFAULT_COUNTRY } from "@/features/places/default-country";
import { useCountries } from "@/features/places/use-countries";
import { ApiError } from "@/lib/api/api-error";
import type { Seller, SellerInput } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { useSaveSeller } from "./use-save-seller";

/** What invoices say about us, and how they are numbered. */
export function SellerDialog({
  seller,
  onClose,
}: {
  /** The company to change. Leave out to add one. */
  seller?: Seller;
  onClose: () => void;
}) {
  const save = useSaveSeller(seller?.id);
  const [values, setValue] = useFormState<SellerInput>(
    seller ?? {
      legal_name: "",
      address: "",
      country_code: DEFAULT_COUNTRY,
      invoice_prefix: "INV",
      credit_prefix: "CN",
      is_default: false,
    },
  );
  const country = useCountries().data?.find(
    (item) => item.code === values.country_code,
  );
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={seller ? `Edit ${seller.legal_name}` : "New company"}
      submitLabel={seller ? "Save changes" : "Add company"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <TextField
        label="Legal name"
        required
        error={error?.fields.legal_name}
        value={values.legal_name}
        onChange={(name) => setValue("legal_name", name)}
      />
      <TextField
        label={country?.tax_number_label ?? "Tax number"}
        hint="Without one, invoices have no tax."
        error={error?.fields.tax_number}
        value={values.tax_number}
        onChange={(number) => setValue("tax_number", number)}
      />
      <AddressFields
        value={values}
        errors={error?.fields}
        onChange={(name, value) =>
          setValue(name, value as SellerInput[typeof name])
        }
      />
      <TextField
        label="Email"
        type="email"
        error={error?.fields.email}
        value={values.email}
        onChange={(email) => setValue("email", email)}
      />
      <TextField
        label="Phone"
        error={error?.fields.phone}
        value={values.phone}
        onChange={(phone) => setValue("phone", phone)}
      />
      <TextAreaField
        label="How to pay"
        hint="Bank account or UPI address, printed on invoices."
        error={error?.fields.payment_details}
        value={values.payment_details}
        onChange={(text) => setValue("payment_details", text)}
      />
      <div className="grid grid-cols-2 gap-3">
        <TextField
          label="Invoice numbers start with"
          hint={`Such as ${values.invoice_prefix || "INV"}/26-27/00001.`}
          required
          maxLength={4}
          error={error?.fields.invoice_prefix}
          value={values.invoice_prefix}
          onChange={(prefix) => setValue("invoice_prefix", prefix)}
        />
        <TextField
          label="Credit notes start with"
          required
          maxLength={4}
          error={error?.fields.credit_prefix}
          value={values.credit_prefix}
          onChange={(prefix) => setValue("credit_prefix", prefix)}
        />
      </div>
      <TextAreaField
        label="Sentence for sales without tax"
        hint="Needed for special economic zones and customers abroad. Ask your accountant for the wording."
        error={error?.fields.zero_rated_note}
        value={values.zero_rated_note}
        onChange={(text) => setValue("zero_rated_note", text)}
      />
      <TextField
        label="Last line of invoices"
        error={error?.fields.footer}
        value={values.footer}
        onChange={(text) => setValue("footer", text)}
      />
      <Checkbox
        label="Use for every customer without another choice"
        isChecked={values.is_default}
        onChange={(isDefault) => setValue("is_default", isDefault)}
      />
    </FormDialog>
  );
}
