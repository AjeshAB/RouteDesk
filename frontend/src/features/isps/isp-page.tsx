"use client";

import { Pencil } from "lucide-react";
import { useRouter } from "next/navigation";

import { ButtonLink } from "@/components/ui/button";
import { MoreMenu } from "@/components/ui/more-menu";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { SectionTabs } from "@/components/ui/section-tabs";
import { useCan } from "@/features/auth/current-user-provider";
import { contactsAndFiles } from "@/features/contacts/contacts-and-files";
import { DetailsView } from "@/features/fields/details-view";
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
            <MoreMenu
              label="More for this ISP"
              deletion={
                canDelete && {
                  noun: "ISP",
                  name: isp.name,
                  removal,
                  onDeleted: () => router.push("/operations/isps"),
                  children:
                    "Its contacts and files are removed too. An ISP that has links cannot be deleted, but you can stop offering it.",
                }
              }
            />
            {canEdit && (
              <ButtonLink
                icon={Pencil}
                look="primary"
                href={`/operations/isps/${id}/edit`}
              >
                Edit
              </ButtonLink>
            )}
          </>
        }
      />
      <SectionTabs
        label="Parts of this ISP"
        sections={[
          {
            key: "links",
            label: "Links",
            isHidden: !canSeeLinks,
            content: <LinkList title="Links" ispId={id} />,
          },
          contactsAndFiles({ owner: { kind: "isp", id }, canEdit }),
          {
            key: "details",
            label: "Details",
            content: <DetailsView record="isp" details={isp.details} />,
          },
          {
            key: "history",
            label: "History",
            content: <HistoryPanel entityType="isp" id={id} />,
          },
        ]}
      />
    </>
  );
}
