import { unwrap } from "@/lib/api/client";
import { deleteExpense } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes an expense with its files. */
export function useDeleteExpense(id: string) {
  return useChange(() => unwrap(deleteExpense({ path: { id } })), "delete");
}
