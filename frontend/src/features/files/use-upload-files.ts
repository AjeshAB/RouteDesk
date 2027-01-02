import { useMutation, useQueryClient } from "@tanstack/react-query";

import type { RecordOwner } from "@/lib/api/generated";

import { uploadFile, type AboutUpload } from "./upload-file";

interface Upload {
  files: File[];
  /** What is said about all of them. */
  about: AboutUpload;
  /** Called after each file, so that a second try leaves it out. */
  onUploaded: (file: File) => void;
}

/** Adds files to a record, one after the other. Stops at the first problem. */
export function useUploadFiles(owner: RecordOwner) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({ files, about, onUploaded }: Upload) => {
      for (const file of files) {
        await uploadFile(owner, file, about);
        onUploaded(file);
      }
    },
    meta: { sound: "save" },
    // Also after a problem, because files before it are there already.
    onSettled: () => void queryClient.invalidateQueries(),
  });
}
