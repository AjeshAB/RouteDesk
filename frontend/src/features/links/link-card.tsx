"use client";

import { ArrowRight } from "lucide-react";

import { ButtonLink } from "@/components/ui/button";
import { FactList } from "@/components/ui/fact-list";
import { Panel } from "@/components/ui/panel";
import { usePortalPath } from "@/features/auth/use-portal-path";
import { formatValue } from "@/features/fields/format-value";
import { useRecordFields } from "@/features/fields/use-record-fields";
import { LinkLiveRow } from "@/features/monitoring/link-live-row";
import type { Link } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";

import { formatSpeed } from "./format-speed";
import { linkName } from "./link-name";
import { StageBadge } from "./link-stage";

/** Keys of the built-in details that people look up most. */
const DETAILS = [
  "static_ipv4",
  "gateway",
  "customer_id",
  "account_id",
  "account_number",
];

/** One link on the page of its location: what it is and how it works now. */
export function LinkCard({ link }: { link: Link }) {
  const portalPath = usePortalPath();
  // Leaves out those that were hidden under Settings > Form fields.
  const details = useRecordFields("link")
    .flatMap((group) => group.fields)
    .filter((field) => DETAILS.includes(field.key));
  return (
    <Panel
      title={linkName(link)}
      description={link.code}
      actions={
        <>
          <span className="self-center">
            <StageBadge stage={link.stage} />
          </span>
          <ButtonLink
            icon={ArrowRight}
            href={portalPath(`/links/${link.id}`)}
            aria-label={`Open ${linkName(link)}`}
          >
            Open
          </ButtonLink>
        </>
      }
    >
      <LinkLiveRow
        linkId={link.id}
        locationId={link.location_id}
        code={link.code}
      />
      <FactList
        facts={[
          { label: "Connection type", value: link.connection_type_name },
          {
            label: "Speed",
            value: formatSpeed(link.download_mbps, link.upload_mbps),
          },
          { label: "Circuit ID", value: link.circuit_id },
          ...details.map((field) => ({
            label: field.label,
            value: formatValue(field, link.details[field.key]),
          })),
          {
            label: "Live since",
            value: link.live_on && formatDate(link.live_on),
          },
          {
            label: "Ended on",
            value: link.terminated_on && formatDate(link.terminated_on),
          },
        ]}
      />
    </Panel>
  );
}
