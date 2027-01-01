"use client";

import type { ReactNode } from "react";

import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FilterSelect } from "@/components/ui/filter-select";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { TextLink } from "@/components/ui/text-link";
import { usePortalPath } from "@/features/auth/use-portal-path";
import type { Link, Stage } from "@/lib/api/generated";
import { useDebouncedValue } from "@/lib/use-debounced-value";
import { useListFilters } from "@/lib/use-list-filters";

import { formatSpeed } from "./format-speed";
import { STAGES, StageBadge } from "./link-stage";
import { useLinks } from "./use-links";

interface LinkListProps {
  title?: string;
  actions?: ReactNode;
  /** Shows only the links at this location. */
  locationId?: string;
  /** Shows only the links of this ISP. */
  ispId?: string;
}

const STAGE_OPTIONS = Object.entries(STAGES).map(([value, { label }]) => ({
  value,
  label,
}));

/** ISP links, with search and a filter. */
export function LinkList({ title, actions, locationId, ispId }: LinkListProps) {
  const portalPath = usePortalPath();
  const { filters, setFilter, page, setPage } = useListFilters({
    search: "",
    stage: "",
  });
  const links = useLinks({
    search: useDebouncedValue(filters.search) || undefined,
    stage: (filters.stage as Stage) || undefined,
    location_id: locationId,
    isp_id: ispId,
    page,
  });
  const columns: Column<Link>[] = [
    {
      header: "Link",
      render: (link) => (
        <>
          <TextLink href={portalPath(`/links/${link.id}`)}>
            {[link.isp_name, link.role_name].filter(Boolean).join(", ")}
          </TextLink>
          <span className="text-ink-muted block text-sm">{link.code}</span>
        </>
      ),
    },
    ...(locationId
      ? []
      : [
          {
            header: "Location",
            render: (link: Link) => (
              <>
                {link.location_name}
                <span className="text-ink-muted block text-sm">
                  {link.project_name}
                </span>
              </>
            ),
          },
        ]),
    { header: "Connection", render: (link) => link.connection_type_name },
    {
      header: "Speed",
      render: (link) => formatSpeed(link.download_mbps, link.upload_mbps),
    },
    { header: "Circuit", render: (link) => link.circuit_id },
    { header: "Stage", render: (link) => <StageBadge stage={link.stage} /> },
  ];
  // At one location there are only a few links, so nothing to search.
  const hasFilters = !locationId;
  return (
    <Panel title={title} actions={actions}>
      {hasFilters && (
        <div className="flex flex-wrap gap-3">
          <SearchInput
            label="Search by ISP, location, circuit or IP"
            value={filters.search}
            onChange={(text) => setFilter("search", text)}
          />
          <FilterSelect
            label="Stage"
            anyLabel="Any stage"
            options={STAGE_OPTIONS}
            value={filters.stage}
            onChange={(stage) => setFilter("stage", stage)}
          />
        </div>
      )}
      {links.isPending && <Loading />}
      <ErrorAlert error={links.error} />
      {links.data && (
        <>
          <DataTable
            caption="ISP links"
            columns={columns}
            rows={links.data.items}
            rowKey={(link) => link.id}
            emptyMessage={
              filters.search || filters.stage
                ? "No links match."
                : "No links yet."
            }
          />
          <Pagination
            page={links.data.page}
            pageSize={links.data.page_size}
            total={links.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
