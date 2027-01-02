import { unwrap } from "@/lib/api/client";
import { deleteProject } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a project. */
export function useDeleteProject(id: string) {
  return useChange(() => unwrap(deleteProject({ path: { id } })), "delete");
}
