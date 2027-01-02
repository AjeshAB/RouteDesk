"use client";

import { Power, PowerOff } from "lucide-react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import type { ScheduledReportResponse } from "@/lib/api/generated";

import { inputOf } from "./report-input";
import { useSaveEmailReport } from "./use-save-email-report";

/** Switches a report on or off without opening it. */
export function SwitchReport({ report }: { report: ScheduledReportResponse }) {
  const save = useSaveEmailReport(report.id);
  const verb = report.is_on ? "Switch off" : "Switch on";
  return (
    <>
      <ErrorAlert error={save.error} />
      <Button
        icon={report.is_on ? PowerOff : Power}
        aria-label={`${verb} ${report.name}`}
        isBusy={save.isPending}
        onClick={() =>
          save.mutate({ ...inputOf(report), is_on: !report.is_on })
        }
      >
        {verb}
      </Button>
    </>
  );
}
