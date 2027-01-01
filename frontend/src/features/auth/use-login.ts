import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { loadPage } from "@/lib/load-page";
import { login, type LoginRequest } from "@/lib/api/generated";

/** Logs in, then lets the start page pick the right portal. */
export function useLogin() {
  return useMutation({
    mutationFn: (body: LoginRequest) => unwrap(login({ body })),
    onSuccess: () => loadPage("/"),
  });
}
