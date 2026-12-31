import type { RoleSet, RoleSummary } from "@/lib/api/generated";

/**
 * Works out a user's roles after applying a set.
 *
 * Adds to what they have. If the set is for the other portal it replaces their
 * roles instead, because one login cannot open both portals.
 */
export function applyRoleSet(
  current: Pick<RoleSummary, "id" | "portal">[],
  set: Pick<RoleSet, "roles">,
): string[] {
  const portal = set.roles[0]?.portal;
  const kept = portal
    ? current.filter((role) => role.portal === portal)
    : current;
  return [...new Set([...kept, ...set.roles].map((role) => role.id))];
}
