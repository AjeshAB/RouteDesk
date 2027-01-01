"use client";

import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import type { StageMove } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";

import { STAGES } from "./link-stage";
import { StageDialog } from "./stage-dialog";
import { StageSteps } from "./stage-steps";
import { useLinkStages } from "./use-link-stages";

/** How far a link is, what can happen next, and what happened before. */
export function StagePanel({ linkId }: { linkId: string }) {
  const { data, error } = useLinkStages(linkId);
  const [move, setMove] = useState<StageMove | null>(null);
  if (!data) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <Panel title="Progress">
      <StageSteps stage={data.stage} />
      {data.moves.length > 0 && (
        <div className="flex flex-wrap gap-2">
          {data.moves.map((item) => (
            <Button
              key={item.to}
              // Steps that need a reason go back or end the link.
              look={item.needs_note ? "secondary" : "primary"}
              onClick={() => setMove(item)}
            >
              {item.label}
            </Button>
          ))}
        </div>
      )}
      <details>
        <summary className="text-ink-soft font-medium">Earlier steps</summary>
        <ol className="mt-3 flex flex-col gap-2">
          {data.events.map((event, index) => (
            // Steps are only ever added, and never have an id of their own.
            <li key={data.events.length - index}>
              <span className="font-medium">
                {STAGES[event.to_stage].label}
              </span>
              <span className="text-ink-muted ml-2 text-sm">
                {formatDate(event.happened_on)}
                {event.actor_name && ` by ${event.actor_name}`}
              </span>
              {event.note && (
                <p className="text-ink-soft whitespace-pre-line">
                  {event.note}
                </p>
              )}
            </li>
          ))}
        </ol>
      </details>
      {move && (
        <StageDialog
          linkId={linkId}
          from={data.stage}
          move={move}
          onClose={() => setMove(null)}
        />
      )}
    </Panel>
  );
}
