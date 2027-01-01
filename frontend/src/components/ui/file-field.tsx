import { Field } from "./field";

interface FileFieldProps {
  label: string;
  hint?: string;
  error?: string;
  /** Which files can be chosen, such as ".xlsx". */
  accept: string;
  /** Lets the person choose several files at once. */
  multiple?: boolean;
  disabled?: boolean;
  onPick: (files: File[]) => void;
}

/** Lets a person choose files from their device. */
export function FileField({
  label,
  hint,
  error,
  onPick,
  ...rest
}: FileFieldProps) {
  return (
    <Field label={label} hint={hint} error={error}>
      {(control) => (
        <input
          {...control}
          {...rest}
          type="file"
          onClick={(event) => {
            // Otherwise choosing the same file again, once it is corrected,
            // would not count as a change.
            event.currentTarget.value = "";
          }}
          onChange={(event) => {
            const files = Array.from(event.target.files ?? []);
            if (files.length > 0) onPick(files);
          }}
          className="border-line rounded-control file:bg-well file:rounded-control min-h-11 w-full max-w-xl border p-1.5 file:mr-3 file:min-h-8 file:border-0 file:px-3 file:font-semibold disabled:opacity-50"
        />
      )}
    </Field>
  );
}
