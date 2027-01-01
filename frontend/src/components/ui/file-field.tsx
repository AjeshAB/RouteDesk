import { Field } from "./field";

interface FileFieldProps {
  label: string;
  hint?: string;
  error?: string;
  /** Which files can be chosen, such as ".xlsx". */
  accept: string;
  disabled?: boolean;
  onPick: (file: File) => void;
}

/** Lets a person choose one file from their device. */
export function FileField({
  label,
  hint,
  error,
  accept,
  disabled,
  onPick,
}: FileFieldProps) {
  return (
    <Field label={label} hint={hint} error={error}>
      {(control) => (
        <input
          {...control}
          type="file"
          accept={accept}
          disabled={disabled}
          onClick={(event) => {
            // Otherwise choosing the same file again, once it is corrected,
            // would not count as a change.
            event.currentTarget.value = "";
          }}
          onChange={(event) => {
            const file = event.target.files?.[0];
            if (file) onPick(file);
          }}
          className="border-line rounded-control file:bg-well file:rounded-control min-h-11 w-full max-w-xl border p-1.5 file:mr-3 file:min-h-8 file:border-0 file:px-3 file:font-semibold disabled:opacity-50"
        />
      )}
    </Field>
  );
}
