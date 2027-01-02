import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";

import { useListOptions } from "@/features/lists/use-list-options";
import type { ListMeaning, RecordOwnerKind } from "@/lib/api/generated";

import { uploadFile } from "./upload-file";

/** A file that is added to a new record, and what it is. */
export interface NewFile {
  file: File;
  meaning: ListMeaning;
}

/**
 * Saves a new record and then adds its files, in one step for the person.
 *
 * If a file fails, the record is there already. `isSaved` says so, and the next
 * try only adds the files that are still missing.
 */
export function useSaveWithFiles<Input>(
  ownerKind: RecordOwnerKind,
  save: (input: Input) => Promise<{ id: string }>,
) {
  const queryClient = useQueryClient();
  const types = useListOptions().data ?? [];
  const savedId = useRef<string | null>(null);
  const uploaded = useRef(new Set<File>());
  const [isSaved, setIsSaved] = useState(false);
  const mutation = useMutation({
    mutationFn: async ({
      input,
      files,
    }: {
      input: Input;
      files: NewFile[];
    }) => {
      savedId.current ??= (await save(input)).id;
      setIsSaved(true);
      const owner = { kind: ownerKind, id: savedId.current };
      for (const { file, meaning } of files) {
        if (uploaded.current.has(file)) continue;
        const type = types.find((type) => type.meaning === meaning);
        await uploadFile(owner, file, { audience: "staff", type_id: type?.id });
        uploaded.current.add(file);
      }
      return savedId.current;
    },
    meta: { sound: "save" },
    // Also after a problem, because the record can be there already.
    onSettled: () => void queryClient.invalidateQueries(),
  });
  return { ...mutation, isSaved };
}
