import { MailOpen, Send } from "lucide-react";

import type { MailDirection } from "@/lib/api/generated";

/** An arrow out or an open envelope, with the word for screen readers. */
export function MailDirectionIcon({ direction }: { direction: MailDirection }) {
  const Icon = direction === "sent" ? Send : MailOpen;
  const label = direction === "sent" ? "Sent" : "Received";
  return (
    <span title={label} className="text-ink-muted inline-flex shrink-0">
      <Icon size={16} aria-hidden />
      <span className="sr-only">{label}</span>
    </span>
  );
}
