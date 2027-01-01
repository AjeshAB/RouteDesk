import type { Permission } from "@/lib/auth/permissions";

/** What a customer needs for the dashboard. The API asks for the same. */
export const DASHBOARD_PERMISSIONS: readonly Permission[] = [
  "dashboard.view",
  "locations.view",
  "links.view",
  "monitoring.view",
];
