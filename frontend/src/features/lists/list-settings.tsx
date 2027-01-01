"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { SectionTabs } from "@/components/ui/section-tabs";
import type { ListKey } from "@/lib/api/generated";

import { LIST_NAMES } from "./list-names";
import { ListPanel } from "./list-panel";
import { useListOptions } from "./use-list-options";

const LISTS = Object.keys(LIST_NAMES) as ListKey[];

/** The lists that an administrator can extend, each on its own tab. */
export function ListSettings() {
  const { data: options, error } = useListOptions();
  if (!options) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <SectionTabs
      label="Lists"
      param="list"
      sections={LISTS.map((list) => ({
        key: list,
        label: LIST_NAMES[list].title,
        content: (
          <ListPanel
            key={list}
            list={list}
            options={options.filter((option) => option.list === list)}
          />
        ),
      }))}
    />
  );
}
