import { unwrap } from "@/lib/api/client";
import { replyToTicket } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Answers in a ticket as a customer. */
export function useReplyToTicket(id: string) {
  return useChange((body: string) =>
    unwrap(replyToTicket({ path: { id }, body: { body } })),
  );
}
