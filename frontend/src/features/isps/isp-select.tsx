"use client";

import { SelectField } from "@/components/ui/select-field";

import { useIsps } from "./use-isps";

/** A drop-down list of the ISPs that are offered. */
export function IspSelect({
  error,
  value,
  onChange,
}: {
  error?: string;
  value: string;
  onChange: (id: string) => void;
}) {
  const isps = useIsps();
  return (
    <SelectField
      label="ISP"
      required
      emptyLabel="Choose one"
      error={
        error ?? (isps.error ? "The ISPs could not be loaded." : undefined)
      }
      options={(isps.data ?? [])
        // One that is no longer offered stays where it was used.
        .filter((isp) => isp.is_active || isp.id === value)
        .map((isp) => ({ value: isp.id, label: isp.name }))}
      value={value}
      onChange={onChange}
    />
  );
}
