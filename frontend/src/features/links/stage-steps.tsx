import { Check } from "lucide-react";

import type { Stage } from "@/lib/api/generated";
import { classNames } from "@/lib/class-names";

import { STAGES, STAGES_TO_LIVE } from "./link-stage";

/**
 * The way to a working link, with how far this one is. Hidden for other
 * stages. The steps share one row where there is room and wrap where there is
 * not, as in a narrow panel.
 */
export function StageSteps({ stage }: { stage: Stage }) {
  const current = STAGES_TO_LIVE.indexOf(stage);
  if (current < 0) return null;
  return (
    <ol className="flex flex-wrap gap-1.5">
      {STAGES_TO_LIVE.map((step, index) => {
        const isDone = index < current || stage === "live";
        const isCurrent = index === current && !isDone;
        return (
          <li
            key={step}
            aria-current={index === current ? "step" : undefined}
            className={classNames(
              "flex min-h-9 flex-1 basis-32 items-center gap-1.5 rounded-[10px] px-2.5 text-sm leading-tight font-medium",
              isDone && "bg-good-soft text-good",
              isCurrent && "bg-brand text-on-brand",
              !isDone && !isCurrent && "bg-well text-ink-muted",
            )}
          >
            {isDone ? (
              <Check size={15} aria-label="Done" className="shrink-0" />
            ) : (
              <span className="shrink-0 tabular-nums">{index + 1}</span>
            )}
            {STAGES[step].label}
          </li>
        );
      })}
    </ol>
  );
}
