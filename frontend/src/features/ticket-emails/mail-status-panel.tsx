"use client";

import { Send } from "lucide-react";

import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FactList } from "@/components/ui/fact-list";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { formatDateTime } from "@/lib/format/date-time";

import { useMailStatus } from "./use-mail-status";
import { useSendTestEmail } from "./use-send-test-email";

/** Which mail server and mailbox are in use, and whether they work. */
export function MailStatusPanel() {
  const { data: status, error } = useMailStatus();
  const test = useSendTestEmail();
  return (
    <Panel
      title="Mail server"
      actions={
        status?.sender && (
          <Button
            icon={Send}
            isBusy={test.isPending}
            onClick={() => test.mutate()}
          >
            Send me a test email
          </Button>
        )
      }
    >
      <ErrorAlert error={test.error} />
      {test.data && (
        <Alert tone="good">The test went to {test.data.address}.</Alert>
      )}
      {!status && (error ? <ErrorAlert error={error} /> : <Loading />)}
      {status && (
        <>
          {!status.sender && (
            <Alert tone="warn">
              No mail server is set up, so nobody gets emails. They are only
              written to the log of the server. Whoever runs the server adds it
              in the settings that start with SMTP.
            </Alert>
          )}
          {!status.inbox && (
            <p className="text-ink-soft">
              No mailbox is set up, so emails from customers do not become
              tickets. Whoever runs the server adds it in the settings that
              start with IMAP.
            </p>
          )}
          {status.sending_problem && (
            <Alert tone="warn">
              Emails cannot be sent at the moment and are tried again. The mail
              server said: {status.sending_problem}
            </Alert>
          )}
          {status.inbox_problem && (
            <Alert tone="warn">
              The mailbox cannot be read at the moment and is tried again. The
              problem is: {status.inbox_problem}
            </Alert>
          )}
          <FactList
            facts={[
              { label: "Emails come from", value: status.sender },
              { label: "Mailbox that is read", value: status.inbox },
              {
                label: "Last read",
                value: status.read_at && formatDateTime(status.read_at),
              },
              {
                label: "Waiting to be sent",
                value: status.waiting > 0 && String(status.waiting),
              },
              {
                label: "Given up in the last 7 days",
                value: status.failed > 0 && String(status.failed),
              },
            ].map((fact) => ({ ...fact, value: fact.value || null }))}
          />
        </>
      )}
    </Panel>
  );
}
