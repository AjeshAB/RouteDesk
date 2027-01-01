import { Field } from "@/components/ui/field";
import { PasswordInput } from "@/components/ui/password-input";

interface NewPasswordFieldsProps {
  password: string;
  repeated: string;
  /** Message from the API about the new password. */
  error?: string;
  onPasswordChange: (value: string) => void;
  onRepeatedChange: (value: string) => void;
}

/** A new password, typed twice. Used wherever a password is chosen. */
export function NewPasswordFields({
  password,
  repeated,
  error,
  onPasswordChange,
  onRepeatedChange,
}: NewPasswordFieldsProps) {
  const isDifferent = repeated !== "" && repeated !== password;
  return (
    <>
      <Field
        label="New password"
        hint="At least 12 characters. A few random words work well."
        error={error}
      >
        {(control) => (
          <PasswordInput
            {...control}
            autoComplete="new-password"
            required
            value={password}
            onChange={(event) => onPasswordChange(event.target.value)}
          />
        )}
      </Field>
      <Field
        label="Repeat new password"
        error={isDifferent ? "The two passwords differ." : undefined}
      >
        {(control) => (
          <PasswordInput
            {...control}
            autoComplete="new-password"
            required
            value={repeated}
            onChange={(event) => onRepeatedChange(event.target.value)}
          />
        )}
      </Field>
    </>
  );
}
