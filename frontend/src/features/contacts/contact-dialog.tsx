"use client";

import { FormDialog } from "@/components/ui/form-dialog";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { Contact, ContactInput, ContactOwner } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { useSaveContact } from "./use-save-contact";

/** The single-line inputs, in order. Only the name is required. */
const INPUTS: {
  name: Exclude<keyof ContactInput, "notes">;
  label: string;
  hint?: string;
  type?: string;
}[] = [
  { name: "name", label: "Name" },
  {
    name: "purpose",
    label: "Call them about",
    hint: "For example: support, billing, escalation or access to the site.",
  },
  { name: "job_title", label: "Job title" },
  { name: "phone", label: "Phone", type: "tel" },
  { name: "whatsapp", label: "WhatsApp", type: "tel" },
  { name: "email", label: "Email", type: "email" },
  { name: "available", label: "Available", hint: "For example: 9 am to 6 pm." },
];

/** Name and numbers of a contact. */
export function ContactDialog({
  owner,
  contact,
  onClose,
}: {
  owner: ContactOwner;
  /** The contact to change. Leave out to add one. */
  contact?: Contact;
  onClose: () => void;
}) {
  const save = useSaveContact(owner, contact?.id);
  const [values, setValue] = useFormState<ContactInput>(
    contact ?? { name: "" },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={contact ? `Edit ${contact.name}` : "New contact"}
      submitLabel={contact ? "Save changes" : "Add contact"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      {INPUTS.map(({ name, ...input }) => (
        <TextField
          key={name}
          {...input}
          required={name === "name"}
          error={error?.fields[name]}
          value={values[name]}
          onChange={(text) => setValue(name, text)}
        />
      ))}
      <TextAreaField
        label="Notes"
        hint="Only staff can see this."
        error={error?.fields.notes}
        value={values.notes}
        onChange={(text) => setValue("notes", text)}
      />
    </FormDialog>
  );
}
