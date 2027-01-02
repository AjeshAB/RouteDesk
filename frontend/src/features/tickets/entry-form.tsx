"use client";

import { MessageSquarePlus, Send, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { ApiError } from "@/lib/api/api-error";
import type { Ticket, TicketEntryInput } from "@/lib/api/generated";

import { EntryFields } from "./entry-fields";
import { useSaveEntry } from "./use-save-entry";

const EMPTY: TicketEntryInput = { body: "" };

/**
 * Writes a note, call, visit or reply at the top of the timeline.
 *
 * Folded into one line until someone clicks it, so that the timeline starts
 * high on the page, as in Jira.
 */
export function EntryForm({ ticket }: { ticket: Ticket }) {
  const save = useSaveEntry(ticket.id);
  const [entry, setEntry] = useState(EMPTY);
  const [isOpen, setIsOpen] = useState(false);
  const form = useRef<HTMLFormElement>(null);
  const error = save.error ? ApiError.from(save.error) : null;

  // Whoever opens it wants to write.
  useEffect(() => {
    if (isOpen) form.current?.querySelector("textarea")?.focus();
  }, [isOpen]);

  function close() {
    save.reset();
    setEntry(EMPTY);
    setIsOpen(false);
  }

  if (!isOpen) {
    return (
      <button
        type="button"
        onClick={() => setIsOpen(true)}
        className="rounded-control border-line text-ink-muted hover:border-line-strong hover:text-ink-soft flex min-h-11 w-full items-center gap-2 border px-3 text-left transition-colors"
      >
        <MessageSquarePlus size={17} aria-hidden className="shrink-0" />
        Add a note, call, visit or reply…
      </button>
    );
  }
  return (
    <form
      ref={form}
      onSubmit={(event) => {
        event.preventDefault();
        save.mutate(entry, { onSuccess: close });
      }}
      className="fade-in flex flex-col gap-4"
    >
      <EntryFields
        value={entry}
        ticket={ticket}
        errors={error?.fields ?? {}}
        onChange={setEntry}
      />
      <ErrorAlert error={error} />
      <div className="flex flex-wrap justify-end gap-2">
        <Button icon={X} onClick={close} disabled={save.isPending}>
          Cancel
        </Button>
        <Button
          type="submit"
          look="primary"
          icon={entry.is_public ? Send : MessageSquarePlus}
          isBusy={save.isPending}
        >
          {entry.is_public ? "Send reply" : "Add to timeline"}
        </Button>
      </div>
    </form>
  );
}
