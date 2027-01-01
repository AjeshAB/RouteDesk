"use client";

import { StatGrid } from "@/components/ui/stat-grid";
import { StatTile } from "@/components/ui/stat-tile";

import { type TicketFigure, TICKET_FIGURES } from "./ticket-figures";
import { useTicketCount } from "./use-ticket-count";

/** One count, which fills in when it arrives. */
function FigureTile({ figure }: { figure: TicketFigure }) {
  const { count, error } = useTicketCount(figure.conditions);
  let note = "None";
  if (error) note = "Could not be loaded";
  else if (count === undefined) note = "Loading";
  else if (count > 0) note = figure.note;
  return <StatTile label={figure.label} value={count ?? "–"} note={note} />;
}

/** The few counts that say whether ticket work is waiting. */
export function TicketTotals() {
  return (
    <StatGrid columns={4}>
      {TICKET_FIGURES.map((figure) => (
        <FigureTile key={figure.key} figure={figure} />
      ))}
    </StatGrid>
  );
}
