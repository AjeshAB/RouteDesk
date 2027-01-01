"use client";

import { FilterSelect } from "@/components/ui/filter-select";
import type { ListKey } from "@/lib/api/generated";

import { useListOptions } from "./use-list-options";

interface ListOptionFilterProps {
  list: ListKey;
  label: string;
  anyLabel: string;
  /** Id of the choice, or empty for all. */
  value: string;
  onChange: (id: string) => void;
}

/** Narrows a list down to one choice of an editable list, also a hidden one. */
export function ListOptionFilter({ list, ...rest }: ListOptionFilterProps) {
  const options = (useListOptions().data ?? [])
    .filter((option) => option.list === list)
    .map(({ id, label }) => ({ value: id, label }));
  return <FilterSelect options={options} {...rest} />;
}
