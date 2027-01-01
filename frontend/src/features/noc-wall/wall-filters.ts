import type {
  GetNocWallData,
  WallFilterSettings,
  WallSort,
  WallStatus,
} from "@/lib/api/generated";

import {
  NO_FILTERS,
  toLinkFilter,
  type MonitoringFilters,
} from "@/features/monitoring/monitoring-filters";

/** What the wall is narrowed down to, as it stands in the address. */
export const NO_WALL_FILTERS = {
  ...NO_FILTERS,
  /** Only "down" or only "weak". Empty for both. */
  status: "",
  /** Empty for the longest problem first. */
  sort: "",
  /** The saved filter that was chosen last, to show its name. */
  saved: "",
};

/** The wall's filters as they stand in the address. */
export type WallFilters = typeof NO_WALL_FILTERS;

/** The orders of the wall, with what they mean. */
export const WALL_SORTS: { value: WallSort; label: string }[] = [
  { value: "longest", label: "Longest problem first" },
  { value: "newest", label: "Newest problem first" },
  { value: "name", label: "By project and location" },
];

/** The statuses that the wall can be narrowed down to. */
export const WALL_STATUSES: { value: WallStatus | ""; label: string }[] = [
  { value: "", label: "Down and weak" },
  { value: "down", label: "Only down" },
  { value: "weak", label: "Only weak" },
];

/** Turns the filters into what the API expects for the wall. */
export function toWallQuery(
  filters: WallFilters,
): NonNullable<GetNocWallData["query"]> {
  return {
    ...toLinkFilter(filters),
    status: (filters.status as WallStatus) || undefined,
    sort: (filters.sort as WallSort) || undefined,
  };
}

/** The filters as a saved filter keeps them. */
export function toSettings(filters: WallFilters): WallFilterSettings {
  const query = toWallQuery(filters);
  return {
    search: query.search?.trim() || null,
    project_id: query.project_id ?? null,
    location_id: query.location_id ?? null,
    region: query.region ?? null,
    isp_id: query.isp_id ?? null,
    role_id: query.role_id ?? null,
    connection_type_id: query.connection_type_id ?? null,
    status: query.status ?? null,
    sort: query.sort ?? null,
  };
}

/** The address filters of a saved filter. Whatever it leaves out is cleared. */
export function fromSettings(
  settings: WallFilterSettings,
  savedId: string,
): WallFilters {
  const links: MonitoringFilters = {
    search: settings.search ?? "",
    project: settings.project_id ?? "",
    location: settings.location_id ?? "",
    region: settings.region ?? "",
    isp: settings.isp_id ?? "",
    role: settings.role_id ?? "",
    connection: settings.connection_type_id ?? "",
  };
  return {
    ...links,
    status: settings.status ?? "",
    sort: settings.sort ?? "",
    saved: savedId,
  };
}

/** Whether the filters differ from the saved filter they started from. */
export function isChanged(
  filters: WallFilters,
  settings: WallFilterSettings,
): boolean {
  const saved = fromSettings(settings, filters.saved);
  return (Object.keys(NO_WALL_FILTERS) as (keyof WallFilters)[]).some(
    (name) => name !== "saved" && saved[name] !== filters[name],
  );
}
