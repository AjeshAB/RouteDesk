"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { SearchPicker } from "@/components/ui/search-picker";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { useUsers } from "./use-users";

interface UserSearchProps {
  /** Ids that were picked already, and are left out. */
  excludedIds?: string[];
  onPick: (user: { id: string; name: string }) => void;
}

/** Finds one active member of staff by name or email. */
export function UserSearch({ excludedIds = [], onPick }: UserSearchProps) {
  const [search, setSearch] = useState("");
  const users = useUsers({
    search: useDebouncedValue(search) || undefined,
    is_active: true,
    page_size: 20,
  });
  return (
    <>
      <ErrorAlert error={users.error} />
      <SearchPicker
        label="Search for a person"
        search={search}
        onSearch={setSearch}
        results={users.data?.items
          .filter(
            (user) =>
              !excludedIds.includes(user.id) &&
              !user.roles.some((role) => role.portal === "customer"),
          )
          .map((user) => ({
            id: user.id,
            label: user.full_name,
            description: user.email,
          }))}
        emptyMessage="Nobody matches."
        onPick={({ id, label }) => onPick({ id, name: label })}
      />
    </>
  );
}
