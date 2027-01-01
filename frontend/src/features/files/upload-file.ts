import { ApiError } from "@/lib/api/api-error";
import { unwrap } from "@/lib/api/client";
import {
  createFile,
  type FileInput,
  type RecordOwner,
} from "@/lib/api/generated";

import { MAX_FILE_BYTES } from "./accepted-files";

/** What can be said about a file while it is added. */
export interface AboutUpload {
  type_id?: string;
  audience: FileInput["audience"];
  note?: string;
}

/** Adds one file to a record. An error names the file. */
export async function uploadFile(
  owner: RecordOwner,
  file: File,
  about: AboutUpload,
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
