import { unwrap } from "@/lib/api/client";
import { updateProject, type ProjectInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Changes the details of a project. */
export function useUpdateProject(id: string) {
  return useChange((body: ProjectInput) =>
    unwrap(updateProject({ path: { id }, body })),
  );
}
