"use client";

import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { TextLink } from "@/components/ui/text-link";
import type { Isp } from "@/lib/api/generated";

import { useIsps } from "./use-isps";

const COLUMNS: Column<Isp>[] = [
  {
    header: "ISP",
    render: (isp) => (
      <TextLink href={`/operations/isps/${isp.id}`}>{isp.name}</TextLink>
    ),
  },
  { header: "Links", render: (isp) => isp.link_count },
  {
    header: "Status",
    render: (isp) =>
      isp.is_active ? (
        <Badge tone="good">In use</Badge>
      ) : (
        <Badge>Not offered</Badge>
      ),
  },
];

/** All ISPs. There are few enough to search in the browser. */
export function IspList() {
  const [search, setSearch] = useState("");
  const isps = useIsps();
  const wanted = search.trim().toLowerCase();
  return (
    <Panel>
      <div className="flex">
        <SearchInput
          label="Search by name"
          value={search}
          onChange={setSearch}
        />
      </div>
      {isps.isPending && <Loading />}
      <ErrorAlert error={isps.error} />
      {isps.data && (
        <DataTable
          caption="ISPs"
          columns={COLUMNS}
          rows={isps.data.filter((isp) =>
            isp.name.toLowerCase().includes(wanted),
          )}
          rowKey={(isp) => isp.id}
          emptyMessage="No ISPs match."
        />
      )}
    </Panel>
  );
}
