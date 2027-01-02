"use client";

import { ChartLine } from "lucide-react";

import { ButtonLink } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import { usePortalPath } from "@/features/auth/use-portal-path";

import { MonitoringFacts } from "./monitoring-facts";
import { PingButton } from "./ping-button";
import { useLinkMonitoring } from "./use-link-monitoring";

/** Live status on the page of a link, with the way to its figures. */
export function LinkMonitoringPanel({ linkId }: { linkId: string }) {
  return useCan("monitoring.view") ? <LiveStatus linkId={linkId} /> : null;
}

function LiveStatus({ linkId }: { linkId: string }) {
  const portalPath = usePortalPath();
  const { data: monitoring, error } = useLinkMonitoring(linkId);
  return (
    <Panel
      title="Live status"
      actions={
        <>
          {monitoring?.address && <PingButton linkId={linkId} name="link" />}
          <ButtonLink
            icon={ChartLine}
            href={portalPath(`/links/${linkId}/monitoring`)}
          >
            Uptime and pings
          </ButtonLink>
        </>
      }
    >
      <ErrorAlert error={error} />
      {!monitoring && !error && <Loading />}
      {monitoring && <MonitoringFacts monitoring={monitoring} />}
    </Panel>
  );
}
