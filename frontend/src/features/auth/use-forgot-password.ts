import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { forgotPassword } from "@/lib/api/generated";

/** Asks for a password reset link. */
export function useForgotPassword() {
  return useMutation({
    mutationFn: (email: string) => unwrap(forgotPassword({ body: { email } })),
  });
}
