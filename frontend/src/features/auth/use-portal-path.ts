import { homeFor } from "@/lib/auth/portal-home";

import { useCurrentUser } from "./current-user-provider";

/** Builds addresses inside the signed-in person's own portal. */
export function usePortalPath(): (path: string) => string {
  const { portal } = useCurrentUser();
  const home = homeFor({
    portal,
    must_change_password: false,
    must_set_up_two_factor: false,
  });
  return (path) => `${home}${path}`;
}
