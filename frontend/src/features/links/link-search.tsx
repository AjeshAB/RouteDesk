"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { SearchPicker } from "@/components/ui/search-picker";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { useLinks } from "./use-links";

/** Finds one link by code, circuit, location, project or ISP. */
export function LinkSearch({
  onPick,
}: {
  onPick: (id: string, name: string) => void;
}) {
  const [search, setSearch] = useState("");
  const links = useLinks({
    search: useDebouncedValue(search) || undefined,
    page_size: 10,
  });
  return (
    <>
      <ErrorAlert error={links.error} />
      <SearchPicker
        label="Search for a link"
        search={search}
        onSearch={setSearch}
        results={links.data?.items.map((link) => ({
          id: link.id,
          label: `${link.isp_name} at ${link.location_name}`,
          description: [link.code, link.role_name, link.project_name]
            .filter(Boolean)
            .join(", "),
        }))}
        emptyMessage="No links match."
        onPick={({ id, label }) => onPick(id, label)}
      />
    </>
  );
}
