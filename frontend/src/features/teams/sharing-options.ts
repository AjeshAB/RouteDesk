import type { TicketSharing } from "@/lib/api/generated";

/** How a team shares out its new tickets. */
export const SHARING: Record<TicketSharing, { label: string; hint: string }> = {
  by_hand: {
    label: "By hand",
    hint: "People take tickets themselves, or a Lead assigns them.",
  },
  in_turn: {
    label: "In turn",
    hint: "Each new ticket goes to the next person, in a circle.",
  },
  fewest_open: {
    label: "To whoever has the fewest",
    hint: "Each new ticket goes to the person with the fewest open tickets.",
  },
};
