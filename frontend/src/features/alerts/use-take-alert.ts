import { unwrap } from "@/lib/api/client";
import { takeAlert } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Says that you take care of an alert. */
export function useTakeAlert(id: string) {
  return useChange(() => unwrap(takeAlert({ path: { id } })), "status");
}
