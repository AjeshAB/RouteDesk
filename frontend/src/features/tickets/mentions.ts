import type { TicketPerson } from "@/lib/api/generated";

/** What is typed after an @ that the cursor still touches. Null without one. */
export function mentionBefore(text: string, caret: number): string | null {
  // An @ inside a word is an email address.
  const found = /(?:^|\s|\()@([^@\n]{0,40})$/.exec(text.slice(0, caret));
  return found?.[1] ?? null;
}

/** People whose name starts with what was typed, in any of its words. */
export function suggestPeople(
  people: TicketPerson[],
  typed: string,
): TicketPerson[] {
  const start = typed.toLowerCase();
  return people
    .filter(({ full_name }) => {
      const name = full_name.toLowerCase();
      return name.startsWith(start) || name.includes(` ${start}`);
    })
    .slice(0, 5);
}

/** Replaces what was typed by the whole name. Returns the text and the cursor. */
export function completeMention(
  text: string,
  caret: number,
  name: string,
): { text: string; caret: number } {
  const start = text.slice(0, caret).lastIndexOf("@");
  const head = `${text.slice(0, start)}@${name} `;
  // The name brings a space along, so one that is there already goes.
  return {
    text: head + text.slice(caret).replace(/^ /, ""),
    caret: head.length,
  };
}

/** Ids of everyone whose name follows an @ in a text. */
export function mentionedIds(text: string, people: TicketPerson[]): string[] {
  let rest = text;
  const ids: string[] = [];
  // Long names first, so that "@Anu Thomas" does not count for an "Anu" as well.
  const byLength = [...people].sort(
    (a, b) => b.full_name.length - a.full_name.length,
  );
  for (const name of new Set(byLength.map((person) => person.full_name))) {
    if (!rest.includes(`@${name}`)) continue;
    rest = rest.replaceAll(`@${name}`, "");
    ids.push(
      ...people.filter((it) => it.full_name === name).map((it) => it.id),
    );
  }
  return ids;
}
