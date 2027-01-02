import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { loadPage } from "@/lib/load-page";
import { login, type LoginRequest } from "@/lib/api/generated";

/**
 * Checks the password. Then either lets the start page pick the right portal,
 * or, for people with two-step sign-in, leaves it to the form to ask for the
 * code.
 */
export function useLogin() {
  return useMutation({
    mutationFn: (body: LoginRequest) => unwrap(login({ body })),
    onSuccess: ({ code_needed }) => {
      if (!code_needed) loadPage("/");
    },
  });
}
