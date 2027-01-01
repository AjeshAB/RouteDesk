"use client";

import { useRouter } from "next/navigation";

import { ButtonLink } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { AlertRulesPanel } from "@/features/alerts/alert-rules-panel";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import { ChargesPanel } from "@/features/charges/charges-panel";
import { ContactsPanel } from "@/features/contacts/contacts-panel";
import { DetailsView } from "@/features/fields/details-view";
import { FilesPanel } from "@/features/files/files-panel";
import { HistoryPanel } from "@/features/history/history-panel";
import { LinkPaymentsPanel } from "@/features/isp-payments/link-payments-panel";
import { CredentialsPanel } from "@/features/link-credentials/credentials-panel";
import { EquipmentPanel } from "@/features/link-equipment/equipment-panel";
import { LinkMonitoringPanel } from "@/features/monitoring/link-monitoring-panel";
import { PlaceTickets } from "@/features/tickets/place-tickets";

import { LinkFacts } from "./link-facts";
import { StageBadge } from "./link-stage";
import { StagePanel } from "./stage-panel";
import { useDeleteLink } from "./use-delete-link";
import { useLink } from "./use-link";

/** Page body for a link and everything on it, in both portals. */
export function LinkPage({ id }: { id: string }) {
  const router = useRouter();
  const isStaff = useCurrentUser().portal === "operations";
  const { data: link, error } = useLink(id);
  const removal = useDeleteLink(id);
  const canEdit = useCan("links.edit");
  const canDelete = useCan("links.delete");

  if (!link) return error ? <ErrorAlert error={error} /> : <Loading />;
  const name = [link.isp_name, link.role_name].filter(Boolean).join(", ");
  return (
    <>
      <PageHeader
        title={name}
        description={`Link ${link.code} at ${link.location_name}`}
        actions={
          <>
            <span className="self-center">
              <StageBadge stage={link.stage} />
            </span>
            {canDelete && (
              <DeleteButton
                noun="link"
                name={link.code}
                removal={removal}
                onDeleted={() =>
                  router.push(`/operations/locations/${link.location_id}`)
                }
              >
                Its equipment, passwords, contacts and files are removed too. To
                keep them for later, terminate the link instead.
              </DeleteButton>
            )}
            {canEdit && (
              <ButtonLink look="primary" href={`/operations/links/${id}/edit`}>
                Edit
              </ButtonLink>
            )}
          </>
        }
      />
      <StagePanel linkId={id} />
      <LinkMonitoringPanel linkId={id} />
      <PlaceTickets place={{ kind: "link", id }} />
      <LinkFacts link={link} />
      {/* Customers never get passwords through the portal. */}
      {isStaff && <CredentialsPanel linkId={id} canEdit={canEdit} />}
      <ChargesPanel owner={{ kind: "link", id }} />
      <LinkPaymentsPanel linkId={id} />
      <EquipmentPanel linkId={id} canEdit={canEdit} />
      <ContactsPanel owner={{ kind: "link", id }} canEdit={canEdit} />
      <FilesPanel owner={{ kind: "link", id }} canEdit={canEdit} />
      <DetailsView record="link" details={link.details} />
      <AlertRulesPanel owner={{ kind: "link", id }} />
      <HistoryPanel entityType="link" id={id} />
    </>
  );
}
