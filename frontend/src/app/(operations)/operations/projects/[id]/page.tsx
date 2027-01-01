import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { ProjectPage } from "@/features/projects/project-page";

export const metadata: Metadata = { title: "Project" };

/** Opens one project. */
export default async function ProjectDetailPage({
  params,
}: PageProps<"/operations/projects/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="projects.view">
      <ProjectPage id={id} />
    </RequirePermission>
  );
}
