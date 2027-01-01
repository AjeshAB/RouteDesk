"use client";

import { FactList } from "@/components/ui/fact-list";
import { Panel } from "@/components/ui/panel";
import { TextLink } from "@/components/ui/text-link";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import { usePortalPath } from "@/features/auth/use-portal-path";
import type { Link } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";

import { formatSpeed } from "./format-speed";

/** The main facts about a link. */
export function LinkFacts({ link }: { link: Link }) {
  const portalPath = usePortalPath();
  const isStaff = useCurrentUser().portal === "operations";
  const canOpenLocation = useCan("locations.view");
  const canOpenIsp = useCan("isps.view") && isStaff;
  return (
    <Panel title="Link">
      <FactList
        facts={[
          {
            label: "ISP",
            value: canOpenIsp ? (
              <TextLink href={`/operations/isps/${link.isp_id}`}>
                {link.isp_name}
              </TextLink>
            ) : (
              link.isp_name
            ),
          },
          {
            label: "Location",
            value: canOpenLocation ? (
              <TextLink href={portalPath(`/locations/${link.location_id}`)}>
                {link.location_name}
              </TextLink>
            ) : (
              link.location_name
            ),
          },
          { label: "Project", value: link.project_name },
          { label: "Role", value: link.role_name },
          { label: "Connection type", value: link.connection_type_name },
          { label: "Circuit ID", value: link.circuit_id },
          {
            label: "Speed",
            value: formatSpeed(link.download_mbps, link.upload_mbps),
          },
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
