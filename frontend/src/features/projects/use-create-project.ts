import { unwrap } from "@/lib/api/client";
import { createProject, type ProjectInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a project. */
export function useCreateProject() {
  return useChange((body: ProjectInput) => unwrap(createProject({ body })));
}
