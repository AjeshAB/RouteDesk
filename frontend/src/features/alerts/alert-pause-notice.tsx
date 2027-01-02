"use client";

import { Bell } from "lucide-react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { useCan } from "@/features/auth/current-user-provider";
import type { AlertPause } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

import { OWNER_NAMES } from "./owner-names";
import { useEndAlertPause } from "./use-end-alert-pause";

/** Says that alerts are quiet, until when and why. */
export function AlertPauseNotice({ pause }: { pause: AlertPause }) {
  const end = useEndAlertPause(pause.id);
  const canEdit = useCan("alerts.edit");
  return (
    <div className="rounded-control bg-warn-soft text-warn flex flex-wrap items-center gap-3 px-4 py-2">
      <p className="flex-1">
        <strong className="font-semibold">
          Alerts for {OWNER_NAMES[pause.owner.kind]} are paused until{" "}
          {formatDateTime(pause.ends_at)}
        </strong>
        {pause.actor_name && ` by ${pause.actor_name}`}
        {pause.reason && `: ${pause.reason}`}
      </p>
      {canEdit && (
        <Button icon={Bell} isBusy={end.isPending} onClick={() => end.mutate()}>
          End pause
        </Button>
      )}
      <ErrorAlert error={end.error} />
    </div>
  );
}
