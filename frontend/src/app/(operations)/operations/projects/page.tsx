import { Plus } from "lucide-react";
import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { ProjectList } from "@/features/projects/project-list";
import { ProjectListMenu } from "@/features/projects/project-list-menu";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "Projects" };

/** Each project is one customer, with its locations and links. */
export default async function ProjectsPage() {
  const user = await requirePortal("operations");
  return (
    <RequirePermission permission="projects.view">
      <PageHeader
        title="Projects"
        description="Each project is one customer, with its locations and links."
        actions={
          <>
            <ProjectListMenu />
            {can(user, "projects.create") && (
              <ButtonLink
                icon={Plus}
                look="primary"
                href="/operations/projects/new"
              >
                New project
              </ButtonLink>
            )}
          </>
        }
      />
      <ProjectList />
    </RequirePermission>
  );
}
