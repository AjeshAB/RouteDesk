import { unwrap } from "@/lib/api/client";
import { boostTicket } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Gives a ticket the most urgent priority. */
export function useBoostTicket(id: string) {
  return useChange(() => unwrap(boostTicket({ path: { id } })));
}
