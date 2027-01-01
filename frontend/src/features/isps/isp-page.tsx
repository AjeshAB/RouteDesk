"use client";

import { useRouter } from "next/navigation";

import { ButtonLink } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { useCan } from "@/features/auth/current-user-provider";
import { ContactsPanel } from "@/features/contacts/contacts-panel";
import { DetailsView } from "@/features/fields/details-view";
import { FilesPanel } from "@/features/files/files-panel";
import { HistoryPanel } from "@/features/history/history-panel";
import { LinkList } from "@/features/links/link-list";

import { useDeleteIsp } from "./use-delete-isp";
import { useIsp } from "./use-isp";

/** Page body for an ISP, its contacts and the links it provides. */
export function IspPage({ id }: { id: string }) {
  const router = useRouter();
  const { data: isp, error } = useIsp(id);
  const removal = useDeleteIsp(id);
  const canEdit = useCan("isps.edit");
  const canDelete = useCan("isps.delete");
  const canSeeLinks = useCan("links.view");

  if (!isp) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <>
      <PageHeader
        title={isp.name}
        description={
          isp.is_active ? "Internet provider" : "Not offered for new links"
        }
        actions={
          <>
            {canDelete && (
              <DeleteButton
                noun="ISP"
                name={isp.name}
                removal={removal}
                onDeleted={() => router.push("/operations/isps")}
              >
                Its contacts and files are removed too. An ISP that has links
                cannot be deleted, but you can stop offering it.
              </DeleteButton>
            )}
            {canEdit && (
              <ButtonLink look="primary" href={`/operations/isps/${id}/edit`}>
                Edit
              </ButtonLink>
            )}
          </>
        }
      />
      <ContactsPanel owner={{ kind: "isp", id }} canEdit={canEdit} />
      <FilesPanel owner={{ kind: "isp", id }} canEdit={canEdit} />
      <DetailsView record="isp" details={isp.details} />
      {canSeeLinks && <LinkList title="Links" ispId={id} />}
      <HistoryPanel entityType="isp" id={id} />
    </>
  );
}
