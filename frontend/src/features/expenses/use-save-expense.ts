import { useSaveWithFiles } from "@/features/files/use-save-with-files";
import { unwrap } from "@/lib/api/client";
import {
  createExpense,
  updateExpense,
  type ExpenseInput,
} from "@/lib/api/generated";

/** Adds an expense with its screenshots, or changes the one with this id. */
export function useSaveExpense(id?: string) {
  return useSaveWithFiles("expense", (body: ExpenseInput) =>
    unwrap(
      id ? updateExpense({ path: { id }, body }) : createExpense({ body }),
    ),
  );
}
