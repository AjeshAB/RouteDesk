"use client";

import { useRouter } from "next/navigation";

import { PageHeader } from "@/components/ui/page-header";

import { ProjectForm } from "./project-form";
import { useCreateProject } from "./use-create-project";

/** Page body for adding a project. */
export function ProjectCreator() {
  const router = useRouter();
  const create = useCreateProject();
  return (
    <>
      <PageHeader
        title="New project"
        description="Only the name is needed. Locations and links come next."
      />
      <ProjectForm
        initial={{ name: "", status: "active" }}
        submitLabel="Add project"
        cancelHref="/operations/projects"
        isBusy={create.isPending}
        error={create.error}
        onSubmit={(body) =>
          create.mutate(body, {
            onSuccess: ({ id }) => router.push(`/operations/projects/${id}`),
          })
        }
      />
    </>
  );
}
