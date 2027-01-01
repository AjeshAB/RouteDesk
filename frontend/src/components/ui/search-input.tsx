import { Search } from "lucide-react";

import { TextInput } from "./text-input";

interface SearchInputProps {
  /** Read by screen readers, and shown while the box is empty. */
  label: string;
  value: string;
  onChange: (value: string) => void;
}

/**
 * A search box for a list. Put it in a row (`flex`): it grows to fill the row,
 * and in a column it would grow tall instead.
 */
export function SearchInput({ label, value, onChange }: SearchInputProps) {
  return (
    <div className="relative min-w-0 flex-1 basis-64">
      <Search
        size={18}
        aria-hidden
        className="text-ink-muted absolute top-1/2 left-3.5 -translate-y-1/2"
      />
      <TextInput
        type="search"
        aria-label={label}
        placeholder={label}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="pl-10"
      />
    </div>
  );
}
