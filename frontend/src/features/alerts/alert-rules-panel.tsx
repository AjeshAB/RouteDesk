"use client";

import { ChevronDown } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import type { AlertOwner } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

import { AlertPauseDialog } from "./alert-pause-dialog";
import { AlertPauseNotice } from "./alert-pause-notice";
import { AlertRuleRow } from "./alert-rule-row";
import { useAlertPauses } from "./use-alert-pauses";
import { useAlertRules } from "./use-alert-rules";

/**
 * Who is told about what for a record, and its pauses.
 *
 * The company's list is open. On other pages it is folded up, because most
 * records follow the rules further up.
 */
export function AlertRulesPanel({ owner }: { owner: AlertOwner }) {
  const canView = useCan("alerts.view");
  return canView ? <AlertRules owner={owner} /> : null;
}

/** The panel for people who may see rules. */
function AlertRules({ owner }: { owner: AlertOwner }) {
  const rules = useAlertRules(owner);
  const pauses = useAlertPauses(owner);
  const canEdit = useCan("alerts.edit");
  const [isPausing, setIsPausing] = useState(false);
  const isCompany = owner.kind === "company";
  const own = rules.data?.filter((rule) => rule.source.kind === owner.kind);
  return (
    <Panel
      title={isCompany ? "Rules for everything" : "Alerts"}
      description={
        isCompany
          ? "A project, location or link can have rules of its own, which then count instead."
          : undefined
      }
      actions={
        canEdit && (
          <Button onClick={() => setIsPausing(true)}>Pause alerts</Button>
        )
      }
    >
      <ErrorAlert error={rules.error ?? pauses.error} />
      {pauses.data?.map((pause) => (
        <AlertPauseNotice key={pause.id} pause={pause} />
      ))}
      {rules.isPending && <Loading />}
      {rules.data && (
        <details open={isCompany || undefined} className="group">
          <summary className="flex min-h-11 items-center gap-3 font-medium">
            <ChevronDown
              size={18}
              aria-hidden
              className="text-ink-muted shrink-0 -rotate-90 transition-transform group-open:rotate-0"
            />
            {isCompany || !own?.length
              ? "Who is told about what"
              : `Who is told about what (${plural(own.length, "own rule")})`}
          </summary>
          <ul>
            {rules.data.map((rule) => (
              <AlertRuleRow
                key={rule.event.event}
                owner={owner}
                current={rule}
              />
            ))}
          </ul>
        </details>
      )}
      {isPausing && (
        <AlertPauseDialog owner={owner} onClose={() => setIsPausing(false)} />
      )}
    </Panel>
  );
}
