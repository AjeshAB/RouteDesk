"use client";

import { useRouter } from "next/navigation";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";

import { LinkForm } from "./link-form";
import { useLink } from "./use-link";
import { useUpdateLink } from "./use-update-link";

/** Page body for changing a link. */
export function LinkEditor({ id }: { id: string }) {
  const router = useRouter();
  const { data, error, isFetchedAfterMount } = useLink(id);
  const update = useUpdateLink(id);
  const page = `/operations/links/${id}`;
  return (
    <>
      <PageHeader title={data ? `Edit ${data.code}` : "Edit link"} />
      <ErrorAlert error={error} />
      {/* Waits for a fresh copy, so nobody saves over a colleague's change. */}
      {data && isFetchedAfterMount ? (
        <LinkForm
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
