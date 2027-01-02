import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  changePassword,
  type ChangePasswordRequest,
} from "@/lib/api/generated";

/** Changes the signed-in person's password. */
export function useChangePassword() {
  return useMutation({
    mutationFn: (body: ChangePasswordRequest) =>
      unwrap(changePassword({ body })),
    meta: { sound: "save" },
  });
}
