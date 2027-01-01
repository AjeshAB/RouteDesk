"use client";

import { FilterSelect } from "@/components/ui/filter-select";
import { useCan } from "@/features/auth/current-user-provider";

import { useIsps } from "./use-isps";

/** Narrows a list down to one ISP. Hidden from people who cannot list them. */
export function IspFilter({
  value,
  onChange,
}: {
  value: string;
  onChange: (id: string) => void;
}) {
  const canList = useCan("isps.view");
  const isps = useIsps(canList);
  if (!canList) return null;
  return (
    <FilterSelect
      label="ISP"
      anyLabel="All ISPs"
      options={(isps.data ?? []).map(({ id, name }) => ({
        value: id,
        label: name,
      }))}
      value={value}
      onChange={onChange}
    />
  );
}
