"use client";

import { Eye, Mail, X } from "lucide-react";
import { useState } from "react";

import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import type { ScheduledReportResponse } from "@/lib/api/generated";

import { inputOf } from "./report-input";
import { useReportPreview } from "./use-report-preview";
import { useSendReportToMe } from "./use-send-report-to-me";

/** Shows a report as it would be now. */
export function ReportPreview({ report }: { report: ScheduledReportResponse }) {
  const [isOpen, setIsOpen] = useState(false);
  return (
    <>
      <Button
        icon={Eye}
        look="quiet"
        aria-label={`Preview ${report.name}`}
        onClick={() => setIsOpen(true)}
      >
        Preview
      </Button>
      {isOpen && (
        <PreviewDialog report={report} onClose={() => setIsOpen(false)} />
      )}
    </>
  );
}

function PreviewDialog({
  report,
  onClose,
}: {
  report: ScheduledReportResponse;
  onClose: () => void;
}) {
  const input = inputOf(report);
  const preview = useReportPreview(input);
  const send = useSendReportToMe();
  return (
    <Dialog title={report.name} isWide onClose={onClose}>
      <div className="flex flex-col gap-4">
        <ErrorAlert error={preview.error ?? send.error} />
        {send.data && (
          <Alert tone="good">The report went to {send.data.address}.</Alert>
        )}
        {preview.isPending && <Loading />}
        {preview.data && (
          // Apart from the page: nothing in it can run or read anything here.
          <iframe
            title={preview.data.subject}
            srcDoc={preview.data.html}
            sandbox="allow-popups allow-popups-to-escape-sandbox"
            className="border-line rounded-control h-[60vh] w-full border bg-white"
          />
        )}
        <div className="flex flex-wrap justify-end gap-2">
          <Button icon={X} onClick={onClose}>
            Close
          </Button>
          <Button
            icon={Mail}
            look="primary"
            isBusy={send.isPending}
            onClick={() => send.mutate(input)}
          >
            Email it to me
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
