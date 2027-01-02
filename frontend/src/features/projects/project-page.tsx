"use client";

import { Pencil, Plus } from "lucide-react";
import { useRouter } from "next/navigation";

import { ButtonLink } from "@/components/ui/button";
import { MoreMenu } from "@/components/ui/more-menu";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { SectionTabs } from "@/components/ui/section-tabs";
import { AlertRulesPanel } from "@/features/alerts/alert-rules-panel";
import { useCan } from "@/features/auth/current-user-provider";
import { BillingProfilesPanel } from "@/features/billing-profiles/billing-profiles-panel";
import { ChargesPanel } from "@/features/charges/charges-panel";
import { contactsAndFiles } from "@/features/contacts/contacts-and-files";
import { DetailsView } from "@/features/fields/details-view";
import { HistoryPanel } from "@/features/history/history-panel";
import { InvoiceList } from "@/features/invoices/invoice-list";
import { UpcomingInvoicesPanel } from "@/features/invoices/upcoming-invoices-panel";
import { LocationList } from "@/features/locations/location-list";
import { ProjectStatusPanel } from "@/features/monitoring/project-status-panel";
import { ImportButton } from "@/features/site-imports/import-button";
import { PlaceTickets } from "@/features/tickets/place-tickets";

import { ProjectStatusBadge } from "./project-status";
import { useDeleteProject } from "./use-delete-project";
import { useProject } from "./use-project";

/** Page body for a project, with everything that belongs to it. */
export function ProjectPage({ id }: { id: string }) {
  const router = useRouter();
  const { data: project, error } = useProject(id);
  const removal = useDeleteProject(id);
  const canEdit = useCan("projects.edit");
  const canDelete = useCan("projects.delete");
  const canSeeLocations = useCan("locations.view");
  const canSeeStatus = useCan("monitoring.view");
  const canSeeInvoices = useCan("customer_invoices.view");
  const canAddLocation = useCan("locations.create");
  const canSeeTickets = useCan("tickets.view");
  const canSeeAlerts = useCan("alerts.view");

  if (!project) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <>
      <PageHeader
        title={project.name}
        description={`Project ${project.code}`}
        actions={
          <>
            <span className="self-center">
              <ProjectStatusBadge status={project.status} />
            </span>
            <MoreMenu
              label="More for this project"
              deletion={
                canDelete && {
                  noun: "project",
                  name: project.name,
                  removal,
                  onDeleted: () => router.push("/operations/projects"),
                  children:
                    "Its contacts, files and billing profiles are removed too. A project that still has locations cannot be deleted.",
                }
              }
            />
            {canEdit && (
              <ButtonLink
                icon={Pencil}
                look="primary"
                href={`/operations/projects/${id}/edit`}
              >
                Edit
              </ButtonLink>
            )}
          </>
        }
      />
      <SectionTabs
        label="Parts of this project"
        sections={[
          {
            key: "locations",
            label: "Locations",
            isHidden: !canSeeLocations,
            content: (
              <LocationList
                title="Locations"
                projectId={id}
                actions={
                  <>
                    <ImportButton projectId={id} />
                    {canAddLocation && (
                      <ButtonLink
                        icon={Plus}
                        href={`/operations/locations/new?project=${id}`}
                      >
                        Add location
                      </ButtonLink>
                    )}
                  </>
                }
              />
            ),
          },
          {
            key: "status",
            label: "Live status",
            isHidden: !canSeeStatus,
            content: <ProjectStatusPanel projectId={id} />,
          },
          {
            key: "details",
            label: "Details",
            content: <DetailsView record="project" details={project.details} />,
          },
          {
            key: "tickets",
            label: "Tickets",
            isHidden: !canSeeTickets,
            content: <PlaceTickets place={{ kind: "project", id }} />,
          },
          {
            key: "billing",
            label: "Billing",
            content: (
              <>
                <BillingProfilesPanel projectId={id} canEdit={canEdit} />
                <ChargesPanel owner={{ kind: "project", id }} />
              </>
            ),
          },
          {
            key: "invoices",
            label: "Invoices",
            isHidden: !canSeeInvoices,
            content: (
              <>
                <InvoiceList title="Invoices" projectId={id} />
                <UpcomingInvoicesPanel projectId={id} />
              </>
            ),
          },
          contactsAndFiles({ owner: { kind: "project", id }, canEdit }),
          {
            key: "alerts",
            label: "Alerts",
            isHidden: !canSeeAlerts,
            content: <AlertRulesPanel owner={{ kind: "project", id }} />,
          },
          {
            key: "history",
            label: "History",
            content: <HistoryPanel entityType="project" id={id} />,
          },
        ]}
      />
    </>
  );
}
