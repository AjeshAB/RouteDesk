"use client";

import { Pencil } from "lucide-react";
import { useRouter } from "next/navigation";

import { ButtonLink } from "@/components/ui/button";
import { MoreMenu } from "@/components/ui/more-menu";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { SectionTabs } from "@/components/ui/section-tabs";
import { SideBySide } from "@/components/ui/side-by-side";
import { AlertRulesPanel } from "@/features/alerts/alert-rules-panel";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import { ChargesPanel } from "@/features/charges/charges-panel";
import { useCanSeeCharges } from "@/features/charges/use-can-see-charges";
import { contactsAndFiles } from "@/features/contacts/contacts-and-files";
import { DetailsView } from "@/features/fields/details-view";
import { HistoryPanel } from "@/features/history/history-panel";
import { LinkPaymentsPanel } from "@/features/isp-payments/link-payments-panel";
import { CredentialsPanel } from "@/features/link-credentials/credentials-panel";
import { EquipmentPanel } from "@/features/link-equipment/equipment-panel";
import { LinkMonitoringPanel } from "@/features/monitoring/link-monitoring-panel";
import { PlaceTickets } from "@/features/tickets/place-tickets";

import { LinkFacts } from "./link-facts";
import { linkName } from "./link-name";
import { StageBadge } from "./link-stage";
import { StagePanel } from "./stage-panel";
import { useDeleteLink } from "./use-delete-link";
import { useLink } from "./use-link";
import { useLinkTrail } from "./use-link-trail";

/** Page body for a link and everything on it, in both portals. */
export function LinkPage({ id }: { id: string }) {
  const router = useRouter();
  const isStaff = useCurrentUser().portal === "operations";
  const { data: link, error } = useLink(id);
  const removal = useDeleteLink(id);
  const trailOf = useLinkTrail();
  const canEdit = useCan("links.edit");
  const canDelete = useCan("links.delete");
  const canSeeTickets = useCan("tickets.view");
  const canSeeCharges = useCanSeeCharges();
  const canSeePayments = useCan("isp_payments.view");
  const canSeeAlerts = useCan("alerts.view");

  if (!link) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <>
      <PageHeader
        trail={trailOf(link)}
        title={linkName(link)}
        description={`Link ${link.code}`}
        actions={
          <>
            <span className="self-center">
              <StageBadge stage={link.stage} />
            </span>
            <MoreMenu
              label="More for this link"
              deletion={
                canDelete && {
                  noun: "link",
                  name: link.code,
                  removal,
                  onDeleted: () =>
                    router.push(`/operations/locations/${link.location_id}`),
                  children:
                    "Its equipment, passwords, contacts and files are removed too. To keep them for later, terminate the link instead.",
                }
              }
            />
            {canEdit && (
              <ButtonLink
                icon={Pencil}
                look="primary"
                href={`/operations/links/${id}/edit`}
              >
                Edit
              </ButtonLink>
            )}
          </>
        }
      />
      <SectionTabs
        label="Parts of this link"
        sections={[
          {
            key: "overview",
            label: "Overview",
            content: (
              <>
                <StagePanel linkId={id} />
                <SideBySide>
                  <LinkFacts link={link} />
                  <LinkMonitoringPanel linkId={id} />
                </SideBySide>
              </>
            ),
          },
          {
            key: "details",
            label: "Details",
            // Customers see only what is filled in, which can be nothing.
            isHidden: !isStaff && Object.keys(link.details ?? {}).length === 0,
            content: <DetailsView record="link" details={link.details} />,
          },
          {
            key: "equipment",
            label: isStaff ? "Equipment and logins" : "Equipment",
            content: (
              <>
                <EquipmentPanel linkId={id} canEdit={canEdit} />
                {/* Customers never get passwords through the portal. */}
                {isStaff && <CredentialsPanel linkId={id} canEdit={canEdit} />}
              </>
            ),
          },
          {
            key: "tickets",
            label: "Tickets",
            isHidden: !canSeeTickets,
            content: <PlaceTickets place={{ kind: "link", id }} />,
          },
          {
            key: "billing",
            label: "Costs",
            isHidden: !canSeeCharges && !canSeePayments,
            content: (
              <>
                <ChargesPanel owner={{ kind: "link", id }} />
                <LinkPaymentsPanel linkId={id} />
              </>
            ),
          },
          contactsAndFiles({ owner: { kind: "link", id }, canEdit }),
          {
            key: "alerts",
            label: "Alerts",
            isHidden: !canSeeAlerts,
            content: <AlertRulesPanel owner={{ kind: "link", id }} />,
          },
          {
            key: "history",
            label: "History",
            isHidden: !isStaff,
            content: <HistoryPanel entityType="link" id={id} />,
          },
        ]}
      />
    </>
  );
}
