import type { GroupBy } from "@/lib/api/generated";

/** What the live view and the report can be narrowed down by. Empty means all. */
export const NO_FILTERS = {
  search: "",
  project: "",
  location: "",
  region: "",
  isp: "",
  role: "",
  connection: "",
};

/** The filters as they stand in the address. */
export type MonitoringFilters = typeof NO_FILTERS;

/** Turns the filters into what the API expects. */
export function toLinkFilter(filters: MonitoringFilters) {
  return {
    search: filters.search || undefined,
    project_id: filters.project || undefined,
    location_id: filters.location || undefined,
    region: filters.region || undefined,
    isp_id: filters.isp || undefined,
    role_id: filters.role || undefined,
    connection_type_id: filters.connection || undefined,
  };
}

/** What a page lists: single links, or links added up. */
export type MonitoringView = "link" | GroupBy;

/** The choices of `MonitoringView`. */
export const VIEWS: { value: MonitoringView; label: string }[] = [
  { value: "link", label: "Links" },
  { value: "project", label: "Projects" },
  { value: "location", label: "Locations" },
  { value: "isp", label: "ISPs" },
];
