import { pushAddressQuery, replaceAddressQuery } from "@/lib/use-address-query";

/**
 * The ticket that lies open over a list, as in `?ticket=…`. Kept in the
 * address, so that a reload keeps it open and the address can be shared.
 */
export const TICKET_PARAM = "ticket";

/** The open part of that ticket, apart from the `tab` of the page below it. */
export const TICKET_TAB_PARAM = "ticket-tab";

/**
 * Whether the open ticket was opened on this page, as a step in the history.
 * Closing it then goes back that step, so that "back" afterwards does not open
 * it again.
 */
let wasPushed = false;

/** Opens a ticket over the current page. */
export function openTicketPeek(id: string) {
  const query = new URLSearchParams(window.location.search);
  query.delete(TICKET_TAB_PARAM);
  query.set(TICKET_PARAM, id);
  // Going from one open ticket to the next needs no extra step back.
  if (wasPushed) {
    replaceAddressQuery(query);
  } else {
    pushAddressQuery(query);
    wasPushed = true;
  }
}

/** Closes the ticket that lies over the page. */
export function closeTicketPeek() {
  if (wasPushed) {
    wasPushed = false;
    window.history.back();
    return;
  }
  const query = new URLSearchParams(window.location.search);
  query.delete(TICKET_PARAM);
  query.delete(TICKET_TAB_PARAM);
  replaceAddressQuery(query);
}

/** Forgets the step, once the ticket was closed some other way, such as "back". */
export function forgetTicketPeek() {
  wasPushed = false;
}
