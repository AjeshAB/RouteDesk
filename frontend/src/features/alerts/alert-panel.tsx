"use client";

import { CheckCheck } from "lucide-react";
import type { MouseEvent } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { SidePanel } from "@/components/ui/side-panel";
import { TextLink } from "@/components/ui/text-link";

import { AlertItem } from "./alert-item";
import { useAlerts } from "./use-alerts";
import { useReadAlerts } from "./use-read-alerts";

/**
 * The alerts that are still going on, in a panel on the right, opened from the
 * bell in the top bar. The whole list, with older alerts, is on its own page.
 */
export function AlertPanel({ onClose }: { onClose: () => void }) {
  const alerts = useAlerts({ only_open: true });
  const read = useReadAlerts();
  const shown = alerts.data?.items.length ?? 0;
  const total = alerts.data?.total ?? 0;

  // Opening an alert's record leaves the panel behind, even on the same page.
  function closeOnLink(event: MouseEvent<HTMLElement>) {
    if (event.target instanceof Element && event.target.closest("a")) {
      onClose();
    }
  }

  return (
    <SidePanel
      title="Alerts"
      onClose={onClose}
      footer={
        <p className="flex flex-wrap items-center justify-between gap-2 text-sm">
          <span className="text-ink-muted">
            {total > shown && `The newest ${shown} of ${total}.`}
          </span>
          <TextLink href="/operations/alerts" onClick={onClose}>
            See all alerts
          </TextLink>
        </p>
      }
    >
      <div onClick={closeOnLink}>
        {(alerts.data?.unread ?? 0) > 0 && (
          <div className="flex justify-end pb-2">
            <Button
              icon={CheckCheck}
              isBusy={read.isPending}
              onClick={() => read.mutate()}
            >
              Mark all as seen
            </Button>
          </div>
        )}
        <ErrorAlert error={alerts.error ?? read.error} />
        {alerts.isPending && <Loading />}
        {alerts.data &&
          (alerts.data.items.length === 0 ? (
            <p className="text-ink-muted py-3">Nothing needs attention.</p>
          ) : (
            <ul className="[&>li:first-child]:border-t-0">
              {alerts.data.items.map((alert) => (
                <AlertItem key={alert.id} alert={alert} />
              ))}
            </ul>
          ))}
      </div>
    </SidePanel>
  );
}
