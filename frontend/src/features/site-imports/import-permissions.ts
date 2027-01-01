import type { Permission } from "@/lib/auth/permissions";

/** What a person needs to import. The API asks for the same. */
export const IMPORT_PERMISSIONS: readonly Permission[] = [
  "locations.create",
  "links.create",
  "locations.view",
  "links.view",
  "projects.view",
  "isps.view",
];
