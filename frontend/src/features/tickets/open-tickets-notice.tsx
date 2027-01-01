"use client";

import { Alert } from "@/components/ui/alert";
import { TextLink } from "@/components/ui/text-link";

interface OpenTicketsNoticeProps {
  tickets: { id: string; code: string; subject: string }[];
  /** Address of the ticket pages. */
  path: string;
}

/**
 * Warns that a link has an open ticket already. Only a warning, because two
 * different things can be wrong at once.
 */
export function OpenTicketsNotice({ tickets, path }: OpenTicketsNoticeProps) {
  if (tickets.length === 0) return null;
  return (
    <Alert tone="warn">
      <p>
        This link has an open ticket already. Add to it instead if it is about
        the same thing.
      </p>
      <ul className="mt-1">
        {tickets.map(({ id, code, subject }) => (
          <li key={id}>
            <TextLink href={`${path}/${id}`}>
              {code} {subject}
            </TextLink>
          </li>
        ))}
      </ul>
    </Alert>
  );
}
