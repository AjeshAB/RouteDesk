"use client";

import { ArrowRight, Settings } from "lucide-react";
import { useState } from "react";

import { Button, ButtonLink } from "@/components/ui/button";
import { ChoiceTabs } from "@/components/ui/choice-tabs";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { SectionTabs, type Section } from "@/components/ui/section-tabs";
import { useCan } from "@/features/auth/current-user-provider";
import { usePortalPath } from "@/features/auth/use-portal-path";
import { linkName } from "@/features/links/link-name";
import { useLink } from "@/features/links/use-link";
import { useLinkTrail } from "@/features/links/use-link-trail";
import type { AnalyticsRange } from "@/lib/api/generated";

import { LinkAnalyticsView, type AnalyticsPart } from "./link-analytics-view";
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
  const trailOf = useLinkTrail();
  const link = useLink(id);
  const { data: monitoring, error } = useLinkMonitoring(id);
  const [range, setRange] = useState<AnalyticsRange>("day");
  const [isEditing, setIsEditing] = useState(false);

  if (!link.data || !monitoring) {
    const problem = link.error ?? error;
    return problem ? <ErrorAlert error={problem} /> : <Loading />;
  }
  const { code } = link.data;
  const part = (key: AnalyticsPart, label: string): Section => ({
    key,
    label,
    content: (
      <>
        <ChoiceTabs
          label="Time"
          options={RANGES}
          value={range}
          onChange={setRange}
        />
        <LinkAnalyticsView
          linkId={id}
          range={range}
          limits={monitoring.limits}
          part={key}
        />
      </>
    ),
  });
  return (
    <>
      <PageHeader
        trail={trailOf(link.data)}
        title={`Uptime of ${linkName(link.data)}`}
        description={`Link ${code}`}
        actions={
          <>
            <ButtonLink icon={ArrowRight} href={portalPath(`/links/${id}`)}>
              Open link
            </ButtonLink>
            {canChange && (
              <Button icon={Settings} onClick={() => setIsEditing(true)}>
                Settings
              </Button>
            )}
            {monitoring.address && <PingButton linkId={id} name={code} />}
          </>
        }
      />
      <Panel title="Right now">
        <MonitoringFacts monitoring={monitoring} />
      </Panel>
      <SectionTabs
        label="Figures of this link"
        sections={[
          part("availability", "Uptime and outages"),
          part("charts", "Latency and loss"),
          part("hours", "Busiest hours"),
          {
            key: "pings",
            label: "Ping log",
            content: <PingLog linkId={id} />,
          },
        ]}
      />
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
