import { useId, type ReactNode } from "react";

/** Props that connect an input to its label and messages. */
export interface FieldControlProps {
  id: string;
  "aria-invalid": boolean;
  "aria-describedby": string | undefined;
}

interface FieldProps {
  label: string;
  hint?: string;
  error?: string;
  /** Receives the props to spread on the input. */
  children: (control: FieldControlProps) => ReactNode;
}

/** A label, an input, and a hint or error that screen readers announce with it. */
export function Field({ label, hint, error, children }: FieldProps) {
  const id = useId();
  const messageId = `${id}-message`;
  const message = error ?? hint;
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={id} className="font-medium">
        {label}
      </label>
      {children({
        id,
        "aria-invalid": Boolean(error),
        "aria-describedby": message ? messageId : undefined,
      })}
      {message && (
        <p
          id={messageId}
          className={error ? "text-bad text-sm" : "text-ink-muted text-sm"}
        >
          {message}
        </p>
      )}
    </div>
  );
}
