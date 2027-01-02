import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { sendTestEmail } from "@/lib/api/generated";

/** Emails the person who asks for it. */
export function useSendTestEmail() {
  return useMutation({
    mutationFn: () => unwrap(sendTestEmail()),
    meta: { sound: "save" },
  });
}
