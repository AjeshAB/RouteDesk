import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { resetUserPassword } from "@/lib/api/generated";

/** Gives a user a new temporary password. */
export function useResetUserPassword(id: string) {
  return useMutation({
    mutationFn: () => unwrap(resetUserPassword({ path: { id } })),
    meta: { sound: "save" },
  });
}
