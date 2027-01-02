"use client";

import { Send } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { TextAreaField } from "@/components/ui/text-area-field";
import { ApiError } from "@/lib/api/api-error";
import type { CustomerTicket } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

import { useReplyToTicket } from "./use-reply-to-ticket";

/** Writes to support. For a closed ticket, that opens it again. */
export function ReplyForm({ ticket }: { ticket: CustomerTicket }) {
  const reply = useReplyToTicket(ticket.id);
  const [body, setBody] = useState("");
  const error = reply.error ? ApiError.from(reply.error) : null;
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        reply.mutate(body, { onSuccess: () => setBody("") });
      }}
      className="flex flex-col gap-4"
    >
      <TextAreaField
        label="Your reply"
        hint={
          ticket.can_reply_until
            ? `This ticket is closed. A reply opens it again, until ${formatDateTime(ticket.can_reply_until)}.`
            : undefined
        }
        required
        error={error?.fields.body}
        value={body}
        onChange={setBody}
      />
      <ErrorAlert error={error} />
      <div className="flex justify-end">
        <Button
          icon={Send}
          type="submit"
          look="primary"
          isBusy={reply.isPending}
        >
          Send reply
        </Button>
      </div>
    </form>
  );
}
