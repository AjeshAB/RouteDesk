"use client";

import type { FieldControlProps } from "@/components/ui/field";
import { TextInput } from "@/components/ui/text-input";

interface SignInCodeInputProps {
  control: FieldControlProps;
  value: string;
  /** A backup code has letters, so the phone offers the whole keyboard. */
  isBackupCode?: boolean;
  autoFocus?: boolean;
  onChange: (value: string) => void;
}

/**
 * The box for a code from an authenticator app. Phones offer the number pad
 * and, where they can, the code from a text message or a password manager.
 */
export function SignInCodeInput({
  control,
  value,
  isBackupCode = false,
  autoFocus = false,
  onChange,
}: SignInCodeInputProps) {
  return (
    <TextInput
      {...control}
      required
      autoFocus={autoFocus}
      autoComplete="one-time-code"
      inputMode={isBackupCode ? "text" : "numeric"}
      spellCheck={false}
      maxLength={isBackupCode ? 20 : 10}
      placeholder={isBackupCode ? "XXXX-XXXX-XXXX" : "123456"}
      className="font-mono tracking-widest"
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  );
}
