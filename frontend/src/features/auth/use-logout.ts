import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { loadPage } from "@/lib/load-page";
import { logout } from "@/lib/api/generated";

/** Ends this device's session and returns to the login page. */
export function useLogout() {
  return useMutation({
    mutationFn: () => unwrap(logout()),
    // A full page load, so nothing of the last person stays in memory.
    onSuccess: () => loadPage("/login"),
  });
}
