import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { previewImport } from "@/lib/api/generated";

/** Checks a file for a project. Saves nothing. */
export function usePreviewImport(projectId: string) {
  return useMutation({
    mutationFn: (file: File) =>
      unwrap(previewImport({ path: { id: projectId }, body: file })),
  });
}
