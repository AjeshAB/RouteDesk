"use client";

import { useRouter } from "next/navigation";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";

import { ProjectForm } from "./project-form";
import { useProject } from "./use-project";
import { useUpdateProject } from "./use-update-project";

/** Page body for changing a project. */
export function ProjectEditor({ id }: { id: string }) {
  const router = useRouter();
  const { data, error, isFetchedAfterMount } = useProject(id);
  const update = useUpdateProject(id);
  const page = `/operations/projects/${id}`;
  return (
    <>
      <PageHeader title={data ? `Edit ${data.name}` : "Edit project"} />
      <ErrorAlert error={error} />
      {/* Waits for a fresh copy, so nobody saves over a colleague's change. */}
      {data && isFetchedAfterMount ? (
        <ProjectForm
          initial={data}
          submitLabel="Save changes"
          cancelHref={page}
          isBusy={update.isPending}
          error={update.error}
          onSubmit={(body) =>
            update.mutate(body, { onSuccess: () => router.push(page) })
          }
        />
      ) : (
        !error && <Loading />
      )}
    </>
  );
}
