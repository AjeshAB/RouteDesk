"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Select } from "@/components/ui/select";
import type { ListKey } from "@/lib/api/generated";
import { useAddressFilters } from "@/lib/use-address-filters";

import { LIST_NAMES } from "./list-names";
import { ListPanel } from "./list-panel";
import { useListOptions } from "./use-list-options";

const LISTS = Object.entries(LIST_NAMES).map(([value, { title }]) => ({
  value,
  label: title,
}));

/** The lists that an administrator can extend, one at a time. */
export function ListSettings() {
  const options = useListOptions();
  const { filters, setFilters } = useAddressFilters({ list: "link_role" });
  const list = (
    filters.list in LIST_NAMES ? filters.list : "link_role"
  ) as ListKey;
  return (
    <>
      <Select
        aria-label="List"
        className="sm:max-w-72"
        options={LISTS}
        value={list}
        onChange={(list) => setFilters({ list })}
      />
      <ErrorAlert error={options.error} />
      {options.isPending && <Loading />}
      {options.data && (
        <ListPanel
          key={list}
          list={list}
          options={options.data.filter((option) => option.list === list)}
        />
      )}
    </>
  );
}
