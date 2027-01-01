import { useMutation, useQueryClient } from "@tanstack/react-query";

import { ApiError } from "@/lib/api/api-error";
import { unwrap } from "@/lib/api/client";
import {
  createFile,
  type FileInput,
  type RecordOwner,
} from "@/lib/api/generated";

import { MAX_FILE_BYTES } from "./accepted-files";

interface Upload {
  files: File[];
  /** What is said about all of them. */
  about: { type_id?: string; audience: FileInput["audience"]; note?: string };
  /** Called after each file, so that a second try leaves it out. */
  onUploaded: (file: File) => void;
}

/** Adds files to a record, one after the other. Stops at the first problem. */
export function useUploadFiles(owner: RecordOwner) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({ files, about, onUploaded }: Upload) => {
      for (const file of files) {
        await upload(owner, file, about);
        onUploaded(file);
      }
    },
    // Also after a problem, because files before it are there already.
    onSettled: () => void queryClient.invalidateQueries(),
  });
}

async function upload(
  owner: RecordOwner,
  file: File,
  about: Upload["about"],
): Promise<void> {
  if (file.size > MAX_FILE_BYTES) {
    throw new ApiError("file_too_large", `${file.name} is larger than 20 MB.`);
  }
  try {
    await unwrap(
      createFile({
        query: {
          owner_kind: owner.kind,
          owner_id: owner.id,
          name: file.name,
          ...about,
        },
        body: file,
      }),
    );
  } catch (cause) {
    const error = ApiError.from(cause);
    const reason = error.fields.file ?? error.fields.name ?? error.message;
    throw new ApiError(error.code, `${file.name}: ${reason}`, error.fields);
  }
}
