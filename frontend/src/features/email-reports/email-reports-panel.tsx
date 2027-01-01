"use client";

import { Alert } from "@/components/ui/alert";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { SettingsList } from "@/components/ui/settings-list";
import { useCan } from "@/features/auth/current-user-provider";
import type { ReportKind } from "@/lib/api/generated";

import { DeleteEmailReport } from "./delete-email-report";
import { EmailReportDialog } from "./email-report-dialog";
import { ReportPreview } from "./report-preview";
import { ReportSummary } from "./report-summary";
import { SwitchReport } from "./switch-report";
import { useEmailReports } from "./use-email-reports";

/** Every report with its schedule. */
export function EmailReportsPanel() {
  const { data: list, error } = useEmailReports();
  const canEdit = useCan("alerts.edit");
  if (!list) return error ? <ErrorAlert error={error} /> : <Loading />;
  const allowed = list.kinds.filter((kind) => kind.is_allowed);
  // Setting up a report takes access to what is in it.
  const canChange = (kind: ReportKind) =>
    canEdit && allowed.some((item) => item.kind === kind);
  return (
    <>
      {!list.has_mail_server && (
        <Alert tone="warn">
          No mail server is set up, so nobody gets emails. They are only written
          to the log of the server. Whoever runs the server adds it in the
          settings that start with SMTP.
        </Alert>
      )}
      <SettingsList
        title="Reports"
        description="Who gets which list, and when. Messages about a single link, payment or invoice are set under Alert rules."
        emptyMessage="There are no reports yet."
        items={list.reports}
        canChange={(item) =>
          item === "new" ? canEdit && allowed.length > 0 : canChange(item.kind)
        }
        render={(report) => <ReportSummary report={report} />}
        renderActions={(report) =>
          canChange(report.kind) && (
            <>
              <ReportPreview report={report} />
              <SwitchReport report={report} />
              <DeleteEmailReport id={report.id} name={report.name} />
            </>
          )
        }
        renderDialog={({ item, onClose }) => (
          <EmailReportDialog report={item} list={list} onClose={onClose} />
        )}
      />
    </>
  );
}
