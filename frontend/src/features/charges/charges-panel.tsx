"use client";

import { History, Plus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import type { Charge, ChargeOwner, ChargeSide } from "@/lib/api/generated";

import { ChargeDialog } from "./charge-dialog";
import { ChargeHistoryDialog } from "./charge-history-dialog";
import { ChargeTable } from "./charge-table";
import { MonthlyTotals } from "./monthly-totals";
import { useCharges } from "./use-charges";

/**
 * What a project, location or link costs the customer and us. Hidden from people
 * who may see neither.
 */
export function ChargesPanel({ owner }: { owner: ChargeOwner }) {
  const canSeePrices = useCan("charges.view");
  const canSeeCosts = useCan("charges.view_costs");
  if (!canSeePrices && !canSeeCosts) return null;
  return <Charges owner={owner} access={{ canSeePrices, canSeeCosts }} />;
}

function Charges({
  owner,
  access,
}: {
  owner: ChargeOwner;
  access: { canSeePrices: boolean; canSeeCosts: boolean };
}) {
  const charges = useCharges(owner);
  const canEditPrices = useCan("charges.edit");
  const canEditCosts = useCan("charges.edit_costs");
  const [editing, setEditing] = useState<{
    side: ChargeSide;
    charge?: Charge;
  } | null>(null);
  const [isHistoryOpen, setIsHistoryOpen] = useState(false);
  const sides = [
    {
      side: "customer" as const,
      title: "Customer pays",
      isShown: access.canSeePrices,
      canEdit: canEditPrices,
    },
    {
      side: "isp" as const,
      title: "We pay",
      isShown: access.canSeeCosts,
      canEdit: canEditCosts,
    },
  ].filter((side) => side.isShown);
  return (
    <Panel
      title="Prices and costs"
      description={`Charges for this ${owner.kind}, before tax.`}
      actions={
        <>
          <Button
            icon={History}
            look="quiet"
            onClick={() => setIsHistoryOpen(true)}
          >
            History
          </Button>
          {canEditCosts && access.canSeeCosts && (
            <Button icon={Plus} onClick={() => setEditing({ side: "isp" })}>
              Add cost
            </Button>
          )}
          {canEditPrices && access.canSeePrices && (
            <Button
              icon={Plus}
              onClick={() => setEditing({ side: "customer" })}
            >
              Add price
            </Button>
          )}
        </>
      }
    >
      <ErrorAlert error={charges.error} />
      {charges.isPending && <Loading />}
      {charges.data && (
        <>
          <MonthlyTotals totals={charges.data.monthly} {...access} />
          {sides.map(({ side, title, canEdit }) => (
            <section key={side}>
              <h3 className="font-semibold">{title}</h3>
              <ChargeTable
                side={side}
                charges={charges.data.items.filter(
                  (charge) => charge.side === side,
                )}
                canEdit={canEdit}
                onEdit={(charge) => setEditing({ side, charge })}
              />
            </section>
          ))}
        </>
      )}
      {editing && (
        <ChargeDialog
          owner={owner}
          {...editing}
          onClose={() => setEditing(null)}
        />
      )}
      {isHistoryOpen && (
        <ChargeHistoryDialog
          ownerId={owner.id}
          {...access}
          onClose={() => setIsHistoryOpen(false)}
        />
      )}
    </Panel>
  );
}
