"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { useTicketSearch } from "@/features/tickets/use-ticket-search";
import type { TicketField, TicketQuery } from "@/lib/api/generated";

import { BulkBar } from "./bulk-bar";
import { TicketTable } from "./ticket-table";

interface ListViewProps {
  query: TicketQuery;
  fields: TicketField[];
  columns: string[];
}

/** Tickets as one table with pages. Give it a new `key` for another query. */
export function ListView({ query, fields, columns }: ListViewProps) {
  const [page, setPage] = useState(1);
  const [selected, setSelected] = useState<string[]>([]);
  const { data, error, isPending } = useTicketSearch({ query, page });
  // A ticket can leave the list while it is ticked.
  const chosen = data?.items.filter(({ id }) => selected.includes(id)) ?? [];
  return (
    <>
      <ErrorAlert error={error} />
      {isPending && <Loading />}
      {data && (
        <>
          {chosen.length > 0 && (
            <BulkBar tickets={chosen} onDone={() => setSelected([])} />
          )}
          <TicketTable
            caption="Tickets"
            tickets={data.items}
            fields={fields}
            columns={columns}
            selected={selected}
            onSelect={setSelected}
          />
          <Pagination
            page={data.page}
            pageSize={data.page_size}
            total={data.total}
            onChange={(next) => {
              setPage(next);
              setSelected([]);
            }}
          />
        </>
      )}
    </>
  );
}
