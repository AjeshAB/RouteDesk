import { unwrap } from "@/lib/api/client";
import { updateFile, type FileInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Changes what is said about a file. */
export function useUpdateFile(id: string) {
  return useChange((body: FileInput) =>
    unwrap(updateFile({ path: { id }, body })),
  );
}
