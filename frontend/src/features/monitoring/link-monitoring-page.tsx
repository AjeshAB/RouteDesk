"use client";

import { useState } from "react";

import { Button, ButtonLink } from "@/components/ui/button";
import { ChoiceTabs } from "@/components/ui/choice-tabs";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import { usePortalPath } from "@/features/auth/use-portal-path";
import { useLink } from "@/features/links/use-link";
import type { AnalyticsRange } from "@/lib/api/generated";

import { LinkAnalyticsView } from "./link-analytics-view";
import { MonitorDialog } from "./monitor-dialog";
import { MonitoringFacts } from "./monitoring-facts";
import { PingButton } from "./ping-button";
import { PingLog } from "./ping-log";
import { RANGES } from "./ranges";
import { useLinkMonitoring } from "./use-link-monitoring";

/** Page body for the uptime and the pings of one link, in both portals. */
export function LinkMonitoringPage({ id }: { id: string }) {
  const portalPath = usePortalPath();
  const canChange = useCan("monitoring.toggle");
  const link = useLink(id);
  const { data: monitoring, error } = useLinkMonitoring(id);
  const [range, setRange] = useState<AnalyticsRange>("day");
  const [isEditing, setIsEditing] = useState(false);

  if (!link.data || !monitoring) {
    const problem = link.error ?? error;
    return problem ? <ErrorAlert error={problem} /> : <Loading />;
  }
  const { isp_name, role_name, code, location_name } = link.data;
  return (
    <>
      <PageHeader
        title={`Uptime of ${[isp_name, role_name].filter(Boolean).join(", ")}`}
        description={`Link ${code} at ${location_name}`}
        actions={
          <>
            <ButtonLink href={portalPath(`/links/${id}`)}>Open link</ButtonLink>
            {canChange && (
              <Button onClick={() => setIsEditing(true)}>Settings</Button>
            )}
            {monitoring.address && <PingButton linkId={id} name={code} />}
          </>
        }
      />
      <Panel title="Right now">
        <MonitoringFacts monitoring={monitoring} />
      </Panel>
      <ChoiceTabs
        label="Time"
        options={RANGES}
        value={range}
        onChange={setRange}
      />
      <LinkAnalyticsView linkId={id} range={range} limits={monitoring.limits} />
      <PingLog linkId={id} />
      {isEditing && (
        <MonitorDialog
          linkId={id}
          settings={monitoring.settings}
          onClose={() => setIsEditing(false)}
        />
      )}
    </>
  );
}
