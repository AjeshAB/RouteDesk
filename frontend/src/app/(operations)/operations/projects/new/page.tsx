import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { ProjectCreator } from "@/features/projects/project-creator";

export const metadata: Metadata = { title: "New project" };

/** Adds a project. */
export default function NewProjectPage() {
  return (
    <RequirePermission permission="projects.create">
      <ProjectCreator />
    </RequirePermission>
  );
}
