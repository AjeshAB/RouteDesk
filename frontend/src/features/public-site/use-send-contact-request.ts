import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  sendContactRequest,
  type ContactRequestInput,
} from "@/lib/api/generated";

/** Sends a message from the contact form, which becomes a ticket. */
export function useSendContactRequest() {
  return useMutation({
    mutationFn: (body: ContactRequestInput) =>
      unwrap(sendContactRequest({ body })),
  });
}
