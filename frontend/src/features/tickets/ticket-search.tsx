"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { SearchPicker } from "@/components/ui/search-picker";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { useTicketSearch } from "./use-ticket-search";

/** Finds one ticket by number, subject, place or circuit. */
export function TicketSearch({
  exceptId,
  onPick,
}: {
  /** A ticket that cannot be picked. */
  exceptId: string;
  onPick: (id: string, name: string) => void;
}) {
  const [search, setSearch] = useState("");
  const tickets = useTicketSearch({
    query: { search: useDebouncedValue(search) },
    page_size: 10,
  });
  return (
    <>
      <ErrorAlert error={tickets.error} />
      <SearchPicker
        label="Search for a ticket"
        search={search}
        onSearch={setSearch}
        results={tickets.data?.items
          .filter(
            ({ id, merged_into_id }) => id !== exceptId && !merged_into_id,
          )
          .map((ticket) => ({
            id: ticket.id,
            label: `${ticket.code} ${ticket.subject}`,
            description: [ticket.location_name, ticket.status_name]
              .filter(Boolean)
              .join(", "),
          }))}
        emptyMessage="No tickets match."
        onPick={({ id, label }) => onPick(id, label)}
      />
    </>
  );
}
