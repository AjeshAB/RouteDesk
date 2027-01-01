import type { Ticket, TicketInput } from "@/lib/api/generated";

/** What a ticket is about. A link brings its location and project along. */
export interface Place {
  kind: "project" | "location" | "link";
  id: string;
  name: string;
}

/** The most exact place of a ticket. */
export function placeOf(ticket: Ticket): Place | null {
  if (ticket.link_id) {
    const name = `${ticket.isp_name} at ${ticket.location_name}`;
    return { kind: "link", id: ticket.link_id, name };
  }
  if (ticket.location_id) {
    const name = ticket.location_name ?? "";
    return { kind: "location", id: ticket.location_id, name };
  }
  if (ticket.project_id) {
    const name = ticket.project_name ?? "";
    return { kind: "project", id: ticket.project_id, name };
  }
  return null;
}

/** The place as the API takes it. The backend fills in what follows from it. */
export function placeInput(
  place: Place | null,
): Pick<TicketInput, "project_id" | "location_id" | "link_id"> {
  const idIf = (kind: Place["kind"]) =>
    place?.kind === kind ? place.id : null;
  return {
    project_id: idIf("project"),
    location_id: idIf("location"),
    link_id: idIf("link"),
  };
}
