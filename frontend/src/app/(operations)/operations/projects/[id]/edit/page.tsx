import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { ProjectEditor } from "@/features/projects/project-editor";

export const metadata: Metadata = { title: "Edit project" };

/** Changes one project. */
export default async function EditProjectPage({
  params,
}: PageProps<"/operations/projects/[id]/edit">) {
  const { id } = await params;
  return (
    <RequirePermission permission="projects.edit">
      <ProjectEditor id={id} />
    </RequirePermission>
  );
}
