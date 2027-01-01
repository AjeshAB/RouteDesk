"use client";

import { useRouter } from "next/navigation";

import { ErrorAlert } from "@/components/ui/error-alert";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { DEFAULT_COUNTRY } from "@/features/places/default-country";
import { ProjectSearch } from "@/features/projects/project-search";
import { useProject } from "@/features/projects/use-project";

import { LocationForm } from "./location-form";
import { useCreateLocation } from "./use-create-location";

/** Page body for adding a location. Asks for the project first if none is given. */
export function LocationCreator({ projectId }: { projectId?: string }) {
  const router = useRouter();
  if (projectId) return <NewLocationForm projectId={projectId} />;
  return (
    <>
      <PageHeader title="New location" />
      <Panel title="Which project is it for?">
        <ProjectSearch
          onPick={({ id }) =>
            router.push(`/operations/locations/new?project=${id}`)
          }
        />
      </Panel>
    </>
  );
}

function NewLocationForm({ projectId }: { projectId: string }) {
  const router = useRouter();
  const project = useProject(projectId);
  const create = useCreateLocation();
  return (
    <>
      <PageHeader
        title="New location"
        description={project.data && `For ${project.data.name}.`}
      />
      <ErrorAlert error={project.error} />
      <LocationForm
        initial={{ name: "", status: "active", country_code: DEFAULT_COUNTRY }}
        projectId={projectId}
        submitLabel="Add location"
        cancelHref={`/operations/projects/${projectId}`}
        isBusy={create.isPending}
        error={create.error}
        onSubmit={(location) =>
          create.mutate(
            { project_id: projectId, location },
            {
              onSuccess: ({ id }) => router.push(`/operations/locations/${id}`),
            },
          )
        }
      />
    </>
  );
}
