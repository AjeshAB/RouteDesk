import type { ReactNode } from "react";

import type { TicketColour } from "@/lib/api/generated";

/** Text and ground of each colour. All of them can be read by everyone. */
const COLOURS: Record<TicketColour, string> = {
  grey: "bg-well text-ink-soft",
  blue: "bg-info-soft text-info",
  purple: "bg-tag-purple-soft text-tag-purple",
  teal: "bg-tag-teal-soft text-tag-teal",
  green: "bg-good-soft text-good",
  amber: "bg-warn-soft text-warn",
  red: "bg-bad-soft text-bad",
  pink: "bg-tag-pink-soft text-tag-pink",
};

/** Text and ground of a colour, for other parts that should wear it. */
export function colourLook(colour: TicketColour) {
  return COLOURS[colour];
}

/**
 * Whether a colour read as plain text is one of the known ones, for answers
 * that do not name the type, such as the ticket on the NOC wall.
 */
export function isTicketColour(value: string): value is TicketColour {
  return Object.hasOwn(COLOURS, value);
}

/** A status or priority in the colour that an administrator chose for it. */
export function ColourBadge({
  colour,
  children,
}: {
  colour: TicketColour;
  children: ReactNode;
}) {
  return (
    <span
      className={`inline-block rounded-lg px-2 py-0.5 text-sm font-semibold whitespace-nowrap ${COLOURS[colour]}`}
    >
      {children}
    </span>
  );
}
