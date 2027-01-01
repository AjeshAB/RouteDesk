"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { SettingsList } from "@/components/ui/settings-list";

import { ACTION_KINDS } from "./action-kinds";
import { DeleteTicketRule } from "./delete-ticket-rule";
import { MoveButtons } from "./move-buttons";
import { TicketRuleDialog } from "./ticket-rule-dialog";
import { describeTrigger } from "./triggers";
import { useOrderTicketRules } from "./use-order-ticket-rules";
import { useTicketRules } from "./use-ticket-rules";

/** Every rule, in the order in which they act. */
export function TicketRulesPanel() {
  const { data, error } = useTicketRules();
  const order = useOrderTicketRules();
  if (!data) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <>
      <ErrorAlert error={order.error} />
      <SettingsList
        title="Rules"
        description="What happens to tickets by itself. The rules act from top to bottom, and what one of them changes does not start another."
        emptyMessage="There are no rules yet."
        items={data}
        render={(rule) => (
          <>
            <span className="font-medium">{rule.name}</span>
            <span className="text-ink-muted block text-sm">
              {describeTrigger(rule)}.{" "}
              {rule.actions.map(({ kind }) => ACTION_KINDS[kind]).join(". ")}.
            </span>
          </>
        )}
        renderActions={(rule) => (
          <>
            <MoveButtons
              name={rule.name}
              ids={data.map(({ id }) => id)}
              id={rule.id}
              isBusy={order.isPending}
              onMove={(ids) => order.mutate(ids)}
            />
            <DeleteTicketRule id={rule.id} name={rule.name} />
          </>
        )}
        renderDialog={(props) => <TicketRuleDialog {...props} />}
      />
    </>
  );
}
