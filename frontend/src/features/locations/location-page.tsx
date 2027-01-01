"use client";

import { useRouter } from "next/navigation";

import { ButtonLink } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { AlertRulesPanel } from "@/features/alerts/alert-rules-panel";
import { useCan } from "@/features/auth/current-user-provider";
import { ChargesPanel } from "@/features/charges/charges-panel";
import { ContactsPanel } from "@/features/contacts/contacts-panel";
import { DetailsView } from "@/features/fields/details-view";
import { FilesPanel } from "@/features/files/files-panel";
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
            {canDelete && (
              <DeleteButton
                noun="location"
                name={location.name}
                removal={removal}
                onDeleted={() =>
                  router.push(`/operations/projects/${location.project_id}`)
                }
              >
                Its contacts and files are removed too. A location that still
                has links cannot be deleted.
              </DeleteButton>
            )}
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
      <LocationFacts location={location} />
      <LocationStatusPanel locationId={id} />
      {canSeeLinks && (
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
      )}
      <PlaceTickets place={{ kind: "location", id }} />
      <ChargesPanel owner={{ kind: "location", id }} />
      <ContactsPanel owner={{ kind: "location", id }} canEdit={canEdit} />
      <FilesPanel owner={{ kind: "location", id }} canEdit={canEdit} />
      <DetailsView record="location" details={location.details} />
      <AlertRulesPanel owner={{ kind: "location", id }} />
      <HistoryPanel entityType="location" id={id} />
    </>
  );
}
