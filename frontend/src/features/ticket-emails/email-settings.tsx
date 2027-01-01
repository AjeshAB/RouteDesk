"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { useTicketOptions } from "@/features/tickets/use-ticket-options";

import { MailStatusPanel } from "./mail-status-panel";
import { MessagesForm } from "./messages-form";
import { ReceivedEmailsPanel } from "./received-emails-panel";
import { useTicketEmailSettings } from "./use-ticket-email-settings";

/** Everything about emails between customers and the helpdesk. */
export function EmailSettings() {
  const settings = useTicketEmailSettings();
  const options = useTicketOptions();
  const error = settings.error ?? options.error;
  return (
    <div className="flex flex-col gap-4">
      <MailStatusPanel />
      {settings.data && options.data ? (
        <MessagesForm settings={settings.data} types={options.data.types} />
      ) : error ? (
        <ErrorAlert error={error} />
      ) : (
        <Loading />
      )}
      <ReceivedEmailsPanel />
    </div>
  );
}
