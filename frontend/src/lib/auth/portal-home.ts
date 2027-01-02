import type { CurrentUserResponse, Portal } from "@/lib/api/generated";

/** First page of each portal. */
const PORTAL_HOME: Record<Portal, string> = {
  customer: "/customer",
  operations: "/operations",
};

/** Where a person goes after logging in. */
export function homeFor(
  user: Pick<
    CurrentUserResponse,
    "portal" | "must_change_password" | "must_set_up_two_factor"
  >,
): string {
  if (user.must_change_password) return "/change-password";
  if (user.must_set_up_two_factor) return "/two-step-sign-in";
  return PORTAL_HOME[user.portal];
}
