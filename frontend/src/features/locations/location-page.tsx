"use client";

import { useRouter } from "next/navigation";

import { ButtonLink } from "@/components/ui/button";
import { MoreMenu } from "@/components/ui/more-menu";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { SectionTabs } from "@/components/ui/section-tabs";
import { AlertRulesPanel } from "@/features/alerts/alert-rules-panel";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import { ChargesPanel } from "@/features/charges/charges-panel";
import { useCanSeeCharges } from "@/features/charges/use-can-see-charges";
import { contactsAndFiles } from "@/features/contacts/contacts-and-files";
import { DetailsView } from "@/features/fields/details-view";
import { HistoryPanel } from "@/features/history/history-panel";
import { LinkList } from "@/features/links/link-list";
import { LocationStatusPanel } from "@/features/monitoring/location-status-panel";
import { PlaceTickets } from "@/features/tickets/place-tickets";

import { LocationFacts } from "./location-facts";
import { LocationStatusBadge } from "./location-status";
import { useDeleteLocation } from "./use-delete-location";
import { useLocation } from "./use-location";

/** Page body for a location and its links, in both portals. */
export function LocationPage({ id }: { id: string }) {
  const router = useRouter();
  const { data: location, error } = useLocation(id);
  const removal = useDeleteLocation(id);
  const canEdit = useCan("locations.edit");
  const canDelete = useCan("locations.delete");
  const canSeeLinks = useCan("links.view");
  const canAddLink = useCan("links.create");
  const canSeeTickets = useCan("tickets.view");
  const canSeeCharges = useCanSeeCharges();
  const canSeeAlerts = useCan("alerts.view");
  const isStaff = useCurrentUser().portal === "operations";

  if (!location) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <>
      <PageHeader
        title={location.name}
        description={`Location ${location.code}`}
        actions={
          <>
            <span className="self-center">
              <LocationStatusBadge status={location.status} />
            </span>
            <MoreMenu
              label="More for this location"
              deletion={
                canDelete && {
                  noun: "location",
                  name: location.name,
                  removal,
                  onDeleted: () =>
                    router.push(`/operations/projects/${location.project_id}`),
                  children:
                    "Its contacts and files are removed too. A location that still has links cannot be deleted.",
                }
              }
            />
            {canEdit && (
              <ButtonLink
                look="primary"
                href={`/operations/locations/${id}/edit`}
              >
                Edit
              </ButtonLink>
            )}
          </>
        }
      />
      <SectionTabs
        label="Parts of this location"
        sections={[
          {
            key: "overview",
            label: "Overview",
            content: (
              <>
                <LocationFacts location={location} />
                <LocationStatusPanel locationId={id} />
              </>
            ),
          },
          {
            key: "links",
            label: "Links",
            isHidden: !canSeeLinks,
            content: (
              <LinkList
                title="ISP links"
                locationId={id}
                actions={
                  canAddLink && (
                    <ButtonLink href={`/operations/links/new?location=${id}`}>
                      Add link
                    </ButtonLink>
                  )
                }
              />
            ),
          },
          {
            key: "details",
            label: "Details",
            // Customers see only what is filled in, which can be nothing.
            isHidden:
              !isStaff && Object.keys(location.details ?? {}).length === 0,
            content: (
              <DetailsView record="location" details={location.details} />
            ),
          },
          {
            key: "tickets",
            label: "Tickets",
            isHidden: !canSeeTickets,
            content: <PlaceTickets place={{ kind: "location", id }} />,
          },
          {
            key: "billing",
            label: "Costs",
            isHidden: !canSeeCharges,
            content: <ChargesPanel owner={{ kind: "location", id }} />,
          },
          contactsAndFiles({ owner: { kind: "location", id }, canEdit }),
          {
            key: "alerts",
            label: "Alerts",
            isHidden: !canSeeAlerts,
            content: <AlertRulesPanel owner={{ kind: "location", id }} />,
          },
          {
            key: "history",
            label: "History",
            isHidden: !isStaff,
            content: <HistoryPanel entityType="location" id={id} />,
          },
        ]}
      />
    </>
  );
}
