import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";

import { unwrap } from "@/lib/api/client";
import { revealPassword } from "@/lib/api/generated";

/** How long a password stays on screen. */
const SHOWN_FOR_MS = 30_000;

/** Fetches a password when asked, and forgets it again after 30 seconds. */
export function useRevealedPassword(credentialId: string) {
  const queryClient = useQueryClient();
  const { data, error, isPending, mutate, reset } = useMutation({
    mutationFn: () => unwrap(revealPassword({ path: { id: credentialId } })),
    // Looking at a password adds a line to the link's history.
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["history"] });
    },
    // Does not keep the password in memory once it is off the screen.
    gcTime: 0,
  });
  const password = data?.password;

  useEffect(() => {
    if (password === undefined) return;
    const timer = setTimeout(reset, SHOWN_FOR_MS);
    return () => clearTimeout(timer);
  }, [password, reset]);

  return { password, error, isPending, show: () => mutate(), hide: reset };
}
