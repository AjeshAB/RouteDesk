"use client";

import { useRouter } from "next/navigation";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";

import { IspForm } from "./isp-form";
import { useIsp } from "./use-isp";
import { useUpdateIsp } from "./use-update-isp";

/** Page body for changing an ISP. */
export function IspEditor({ id }: { id: string }) {
  const router = useRouter();
  const { data, error, isFetchedAfterMount } = useIsp(id);
  const update = useUpdateIsp(id);
  const page = `/operations/isps/${id}`;
  return (
    <>
      <PageHeader title={data ? `Edit ${data.name}` : "Edit ISP"} />
      <ErrorAlert error={error} />
      {/* Waits for a fresh copy, so nobody saves over a colleague's change. */}
      {data && isFetchedAfterMount ? (
        <IspForm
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
