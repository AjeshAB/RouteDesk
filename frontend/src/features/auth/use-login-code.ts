import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { loginCode } from "@/lib/api/generated";
import { loadPage } from "@/lib/load-page";

/** Sends the code from the app, then lets the start page pick the portal. */
export function useLoginCode() {
  return useMutation({
    mutationFn: (code: string) => unwrap(loginCode({ body: { code } })),
    onSuccess: () => loadPage("/"),
  });
}
