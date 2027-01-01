import type { TicketCondition } from "@/lib/api/generated";

/** Leaves out the tickets that are done, whatever their status is called. */
export const NOT_CLOSED: TicketCondition = {
  field: "status_group",
  operator: "is_none_of",
  values: ["resolved"],
};

/** One count on the staff dashboard. */
export interface TicketFigure {
  key: string;
  label: string;
  /** Said below the count when there is at least one. */
  note: string;
  /** Which tickets it counts. Every figure counts only tickets that are not closed. */
  conditions: TicketCondition[];
}

/**
 * The counts at the top of the staff dashboard, in order. They are kept few on
 * purpose, so that the page says at a glance whether work is waiting.
 */
export const TICKET_FIGURES: readonly TicketFigure[] = [
  {
    key: "open",
    label: "Open",
    note: "Somebody has to work on them",
    conditions: [
      { field: "status_group", operator: "is_any_of", values: ["open"] },
    ],
  },
  {
    key: "paused",
    label: "Paused",
    note: "Waiting for something",
    conditions: [
      { field: "status_group", operator: "is_any_of", values: ["paused"] },
    ],
  },
  {
    key: "late",
    label: "Late",
    note: "Past their time target",
    conditions: [
      NOT_CLOSED,
      { field: "time_state", operator: "is_any_of", values: ["late"] },
    ],
  },
  {
    key: "mine",
    label: "Assigned to you",
    note: "Not closed yet",
    conditions: [
      NOT_CLOSED,
      { field: "assignees", operator: "is_any_of", values: ["me"] },
    ],
  },
];
