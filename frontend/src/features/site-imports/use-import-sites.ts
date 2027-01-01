import { unwrap } from "@/lib/api/client";
import { importSites } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds the locations and links of a file to a project. */
export function useImportSites(projectId: string) {
  return useChange((file: File) =>
    unwrap(importSites({ path: { id: projectId }, body: file })),
  );
}
