"use client";

import { TextField } from "@/components/ui/text-field";
import { toNumber } from "@/lib/format/to-number";

/** The place of an entry in its list. */
export function PositionField({
  value,
  onChange,
}: {
  value: number;
  onChange: (position: number) => void;
}) {
  return (
    <TextField
      label="Position"
      hint="Lower numbers come first."
      type="number"
      required
      value={value}
      onChange={(text) => onChange(toNumber(text) ?? 0)}
    />
  );
}
