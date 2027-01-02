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
import { useRecordFields } from "@/features/fields/use-record-fields";
import type { Location, LocationStatus } from "@/lib/api/generated";
import { useDebouncedValue } from "@/lib/use-debounced-value";
import { useListFilters } from "@/lib/use-list-filters";

import { LOCATION_STATUSES, LocationStatusBadge } from "./location-status";
import { useLocations } from "./use-locations";

interface LocationListProps {
  title?: string;
  actions?: ReactNode;
  /** Shows only the locations of this project. */
  projectId?: string;
}

/** Locations, with search and a filter. */
export function LocationList({ title, actions, projectId }: LocationListProps) {
  const portalPath = usePortalPath();
  const { filters, setFilter, page, setPage } = useListFilters({
    search: "",
    status: "",
  });
  const locations = useLocations({
    search: useDebouncedValue(filters.search) || undefined,
    status: (filters.status as LocationStatus) || undefined,
    project_id: projectId,
    page,
  });
  // Unless it was hidden under Settings > Form fields.
  const showsSiteId = useRecordFields("location").some((group) =>
    group.fields.some((field) => field.key === "site_id"),
  );
  const columns: Column<Location>[] = [
    {
      header: "Location",
      render: (location) => (
        <>
          <TextLink href={portalPath(`/locations/${location.id}`)}>
            {location.name}
          </TextLink>
          <span className="text-ink-muted block text-sm">
            {location.code}
            {showsSiteId && typeof location.details.site_id === "string" && (
              <> · Site ID {location.details.site_id}</>
            )}
          </span>
        </>
      ),
    },
    ...(projectId
      ? []
      : [
          {
            header: "Project",
            render: (location: Location) => location.project_name,
          },
        ]),
    {
      header: "Place",
      render: (location) =>
        [location.city, location.region_name].filter(Boolean).join(", "),
    },
    { header: "Type", render: (location) => location.type_name },
    { header: "Links", render: (location) => location.link_count },
    {
      header: "Status",
      render: (location) => <LocationStatusBadge status={location.status} />,
    },
  ];
  return (
    <Panel title={title} actions={actions}>
      <div className="flex flex-wrap gap-3">
        <SearchInput
          label="Search by name, site ID, city or address"
          value={filters.search}
          onChange={(text) => setFilter("search", text)}
        />
        <FilterSelect
          label="Status"
          anyLabel="Any status"
          options={LOCATION_STATUSES}
          value={filters.status}
          onChange={(status) => setFilter("status", status)}
        />
      </div>
      {locations.isPending && <Loading />}
      <ErrorAlert error={locations.error} />
      {locations.data && (
        <>
          <DataTable
            caption="Locations"
            columns={columns}
            rows={locations.data.items}
            rowKey={(location) => location.id}
            emptyMessage={
              filters.search || filters.status
                ? "No locations match."
                : "No locations yet."
            }
          />
          <Pagination
            page={locations.data.page}
            pageSize={locations.data.page_size}
            total={locations.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
