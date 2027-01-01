"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import type { ListKey } from "@/lib/api/generated";

import { LIST_NAMES } from "./list-names";
import { ListPanel } from "./list-panel";
import { useListOptions } from "./use-list-options";

/** Every list that an administrator can extend. */
export function ListSettings() {
  const options = useListOptions();
  return (
    <>
      <ErrorAlert error={options.error} />
      {options.isPending && <Loading />}
      {options.data && (
        <div className="grid items-start gap-4 xl:grid-cols-2">
          {(Object.keys(LIST_NAMES) as ListKey[]).map((list) => (
            <ListPanel
              key={list}
              list={list}
              options={options.data.filter((option) => option.list === list)}
            />
          ))}
        </div>
      )}
    </>
  );
}
