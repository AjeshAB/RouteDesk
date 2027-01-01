"use client";

import { useRouter } from "next/navigation";

import { PageHeader } from "@/components/ui/page-header";

import { IspForm } from "./isp-form";
import { useCreateIsp } from "./use-create-isp";

/** Page body for adding an ISP. */
export function IspCreator() {
  const router = useRouter();
  const create = useCreateIsp();
  return (
    <>
      <PageHeader title="New ISP" description="Only the name is needed." />
      <IspForm
        initial={{ name: "", is_active: true }}
        submitLabel="Add ISP"
        cancelHref="/operations/isps"
        isBusy={create.isPending}
        error={create.error}
        onSubmit={(body) =>
          create.mutate(body, {
            onSuccess: ({ id }) => router.push(`/operations/isps/${id}`),
          })
        }
      />
    </>
  );
}
