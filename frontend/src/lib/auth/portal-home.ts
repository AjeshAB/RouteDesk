import type { CurrentUserResponse, Portal } from "@/lib/api/generated";

/** First page of each portal. */
const PORTAL_HOME: Record<Portal, string> = {
  customer: "/customer",
  operations: "/operations",
};

/** Where a person goes after logging in. */
export function homeFor(
  user: Pick<CurrentUserResponse, "portal" | "must_change_password">,
): string {
  return user.must_change_password
    ? "/change-password"
    : PORTAL_HOME[user.portal];
}
