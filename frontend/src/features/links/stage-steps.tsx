import { Check } from "lucide-react";

import type { Stage } from "@/lib/api/generated";
import { classNames } from "@/lib/class-names";

import { STAGES, STAGES_TO_LIVE } from "./link-stage";

/** The way to a working link, with how far this one is. Hidden for other stages. */
export function StageSteps({ stage }: { stage: Stage }) {
  const current = STAGES_TO_LIVE.indexOf(stage);
  if (current < 0) return null;
  return (
    <ol className="grid grid-cols-2 gap-2 sm:grid-cols-3 xl:grid-cols-6">
      {STAGES_TO_LIVE.map((step, index) => {
        const isDone = index < current || stage === "live";
        const isCurrent = index === current && !isDone;
        return (
          <li
            key={step}
            aria-current={index === current ? "step" : undefined}
            className={classNames(
              "rounded-control flex min-h-11 items-center gap-2 px-3 text-sm font-medium",
              isDone && "bg-good-soft text-good",
              isCurrent && "bg-brand text-on-brand",
              !isDone && !isCurrent && "bg-well text-ink-muted",
            )}
          >
            {isDone ? (
              <Check size={16} aria-label="Done" />
            ) : (
              <span>{index + 1}</span>
            )}
            {STAGES[step].label}
          </li>
        );
      })}
    </ol>
  );
}
