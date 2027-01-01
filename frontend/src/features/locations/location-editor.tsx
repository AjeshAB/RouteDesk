"use client";

import { useRouter } from "next/navigation";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";

import { LocationForm } from "./location-form";
import { useLocation } from "./use-location";
import { useUpdateLocation } from "./use-update-location";

/** Page body for changing a location. */
export function LocationEditor({ id }: { id: string }) {
  const router = useRouter();
  const { data, error, isFetchedAfterMount } = useLocation(id);
  const update = useUpdateLocation(id);
  const page = `/operations/locations/${id}`;
  return (
    <>
      <PageHeader title={data ? `Edit ${data.name}` : "Edit location"} />
      <ErrorAlert error={error} />
      {/* Waits for a fresh copy, so nobody saves over a colleague's change. */}
      {data && isFetchedAfterMount ? (
        <LocationForm
          initial={data}
          projectId={data.project_id}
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
