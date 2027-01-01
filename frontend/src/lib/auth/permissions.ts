import type { CurrentUserResponse } from "@/lib/api/generated";

/** A permission key, `module.action`. The backend's catalogue defines them. */
export type Permission = `${string}.${string}`;

/**
 * Whether to show something to this person.
 *
 * This only tidies the screen. The API checks every request itself.
 */
export function can(
  user: Pick<CurrentUserResponse, "permissions">,
  permission: Permission,
): boolean {
  return user.permissions.includes(permission);
}

/** Whether one of these is enough to show something. */
export function canAny(
  user: Pick<CurrentUserResponse, "permissions">,
  permissions: readonly Permission[],
): boolean {
  return permissions.some((permission) => can(user, permission));
}
