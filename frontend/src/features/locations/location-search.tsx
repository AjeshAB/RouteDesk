"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { SearchPicker } from "@/components/ui/search-picker";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { useLocations } from "./use-locations";

/** Finds one location by name, city or project. */
export function LocationSearch({
  onPick,
}: {
  onPick: (id: string, name: string) => void;
}) {
  const [search, setSearch] = useState("");
  const locations = useLocations({
    search: useDebouncedValue(search) || undefined,
    page_size: 10,
  });
  return (
    <>
      <ErrorAlert error={locations.error} />
      <SearchPicker
        label="Search for a location"
        search={search}
        onSearch={setSearch}
        results={locations.data?.items.map((location) => ({
          id: location.id,
          label: location.name,
          description: [location.project_name, location.city]
            .filter(Boolean)
            .join(", "),
        }))}
        emptyMessage="No locations match."
        onPick={({ id, label }) => onPick(id, label)}
      />
    </>
  );
}
