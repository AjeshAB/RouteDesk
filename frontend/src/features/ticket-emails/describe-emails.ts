import type { EntryEmails } from "@/lib/api/generated";

/** Says what became of the emails that carry a reply. Empty if there are none. */
export function describeEmails({ sent, waiting, failed }: EntryEmails): string {
  const people = (count: number) =>
    count === 1 ? "1 person" : `${count} people`;
  return [
    sent > 0 && `Emailed to ${people(sent)}.`,
    waiting > 0 && `The email to ${people(waiting)} is on its way.`,
    failed > 0 && `The email to ${people(failed)} could not be sent.`,
  ]
    .filter(Boolean)
    .join(" ");
}
