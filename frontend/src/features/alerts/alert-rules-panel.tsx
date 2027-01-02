"use client";

import { BellOff } from "lucide-react";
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
 * Who is told about what for a record, and its pauses. Most records follow the
 * rules further up.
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
          : own?.length
            ? `${plural(own.length, "own rule")}. The others come from further up.`
            : "All rules come from further up. A rule that you edit here becomes an own one."
      }
      actions={
        canEdit && (
          <Button icon={BellOff} onClick={() => setIsPausing(true)}>
            Pause alerts
          </Button>
        )
      }
    >
      <ErrorAlert error={rules.error ?? pauses.error} />
      {pauses.data?.map((pause) => (
        <AlertPauseNotice key={pause.id} pause={pause} />
      ))}
      {rules.isPending && <Loading />}
      {rules.data && (
        <ul>
          {rules.data.map((rule) => (
            <AlertRuleRow key={rule.event.event} owner={owner} current={rule} />
          ))}
        </ul>
      )}
      {isPausing && (
        <AlertPauseDialog owner={owner} onClose={() => setIsPausing(false)} />
      )}
    </Panel>
  );
}
