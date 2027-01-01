"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { Field } from "@/components/ui/field";
import { FormDialog } from "@/components/ui/form-dialog";
import { PasswordInput } from "@/components/ui/password-input";
import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { Credential, CredentialKind } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { CREDENTIAL_KINDS } from "./credential-kinds";
import { useSaveCredential } from "./use-save-credential";

const KIND_OPTIONS = Object.entries(CREDENTIAL_KINDS).map(
  ([value, { label }]) => ({ value, label }),
);

/** Username, address and password of a login. */
export function CredentialDialog({
  linkId,
  credential,
  onClose,
}: {
  linkId: string;
  /** The login to change. Leave out to add one. */
  credential?: Credential;
  onClose: () => void;
}) {
  const save = useSaveCredential(linkId, credential?.id);
  const [values, setValue] = useFormState({
    kind: credential?.kind ?? ("wifi" as CredentialKind),
    name: credential?.name ?? CREDENTIAL_KINDS.wifi.label,
    username: credential?.username ?? "",
    address: credential?.address ?? "",
    notes: credential?.notes ?? "",
    password: "",
    isPasswordRemoved: false,
  });
  const error = save.error ? ApiError.from(save.error) : null;

  function changeKind(kind: CredentialKind) {
    // Follows the kind until someone types a name of their own.
    if (values.name === CREDENTIAL_KINDS[values.kind].label) {
      setValue("name", CREDENTIAL_KINDS[kind].label);
    }
    setValue("kind", kind);
  }

  function submit() {
    const { isPasswordRemoved, password, ...login } = values;
    save.mutate(
      {
        ...login,
        // Left out means "keep it", and empty means "remove it".
        password: isPasswordRemoved ? "" : password || undefined,
      },
      { onSuccess: onClose },
    );
  }

  return (
    <FormDialog
      title={credential ? `Edit ${credential.name}` : "New login"}
      submitLabel={credential ? "Save changes" : "Add login"}
      isBusy={save.isPending}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <SelectField
        label="Kind"
        options={KIND_OPTIONS}
        value={values.kind}
        onChange={(kind) => changeKind(kind as CredentialKind)}
      />
      <TextField
        label="Name"
        hint="Tells it apart from others, such as Guest Wi-Fi."
        required
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <TextField
        label={CREDENTIAL_KINDS[values.kind].usernameLabel}
        error={error?.fields.username}
        value={values.username}
        onChange={(text) => setValue("username", text)}
      />
      {!values.isPasswordRemoved && (
        <Field
          label="Password"
          hint={
            credential?.has_password
              ? "Leave empty to keep the stored one."
              : "Stored encrypted. Every look at it is recorded."
          }
          error={error?.fields.password}
        >
          {(control) => (
            <PasswordInput
              {...control}
              // Keeps the browser from offering the person's own password.
              autoComplete="new-password"
              value={values.password}
              onChange={(event) => setValue("password", event.target.value)}
            />
          )}
        </Field>
      )}
      {credential?.has_password && (
        <Checkbox
          label="Remove the stored password"
          isChecked={values.isPasswordRemoved}
          onChange={(isRemoved) => setValue("isPasswordRemoved", isRemoved)}
        />
      )}
      <TextField
        label="Address"
        hint="Where to log in, such as 192.168.1.1."
        error={error?.fields.address}
        value={values.address}
        onChange={(text) => setValue("address", text)}
      />
      <TextAreaField
        label="Notes"
        hint="Do not write passwords here."
        error={error?.fields.notes}
        value={values.notes}
        onChange={(text) => setValue("notes", text)}
      />
    </FormDialog>
  );
}
