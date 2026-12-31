import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { resetPassword, type ResetPasswordRequest } from "@/lib/api/generated";

/** Sets a new password with the secret from a reset link. */
export function useResetPassword() {
  return useMutation({
    mutationFn: (body: ResetPasswordRequest) => unwrap(resetPassword({ body })),
  });
}
