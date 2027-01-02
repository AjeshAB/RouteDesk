"use client";

import { Pencil } from "lucide-react";

import { Button } from "@/components/ui/button";
import { DataTable, type Column } from "@/components/ui/data-table";
import type { Charge, ChargeSide } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";
import { formatPercent } from "@/lib/format/percent";

import { DeleteChargeButton } from "./delete-charge-button";
import { describeCycle, describePricePeriod } from "./describe-cycle";

interface ChargeTableProps {
  side: ChargeSide;
  charges: Charge[];
  canEdit: boolean;
  onEdit: (charge: Charge) => void;
}

/** What one side pays. */
export function ChargeTable({
  side,
  charges,
  canEdit,
  onEdit,
}: ChargeTableProps) {
  const isCustomer = side === "customer";
  const columns: Column<Charge>[] = [
    {
      header: "For",
      render: (charge) => (
        <>
          <strong className="font-semibold">
            {charge.description ?? charge.type_name}
          </strong>
          <span className="text-ink-muted block text-sm">
            {[
              charge.description && charge.type_name,
              charge.quantity > 1 && `${charge.quantity} pieces`,
            ]
              .filter(Boolean)
              .join(", ")}
          </span>
        </>
      ),
    },
    {
      header: "Amount",
      render: (charge) => (
        <>
          {formatMoney(charge.amount, charge.currency)}{" "}
          {describePricePeriod(charge.cycle)}
          {Boolean(charge.discount_bp) && (
            <span className="text-ink-muted block text-sm">
              {formatPercent(charge.discount_bp ?? 0)} discount
            </span>
          )}
        </>
      ),
    },
    {
      header: isCustomer ? "Invoiced" : "Paid",
      render: (charge) => describeCycle(charge.cycle),
    },
    {
      header: "From",
      render: (charge) => (
        <>
          {formatDate(charge.starts_on)}
          {charge.ends_on && (
            <span className="text-ink-muted block text-sm">
              until {formatDate(charge.ends_on)}
            </span>
          )}
        </>
      ),
    },
    {
      header: isCustomer ? "Invoiced until" : "Paid until",
      render: (charge) =>
        charge.billed_until ? formatDate(charge.billed_until) : "Not yet",
    },
    ...(canEdit
      ? [
          {
            header: "Actions",
            render: (charge: Charge) => (
              <div className="flex gap-2">
                <Button
                  icon={Pencil}
                  aria-label={`Edit ${charge.description ?? charge.type_name}`}
                  onClick={() => onEdit(charge)}
                >
                  Edit
                </Button>
                <DeleteChargeButton charge={charge} />
              </div>
            ),
          },
        ]
      : []),
  ];
  return (
    <DataTable
      caption={isCustomer ? "What the customer pays" : "What we pay"}
      columns={columns}
      rows={charges}
      rowKey={(charge) => charge.id}
      emptyMessage={isCustomer ? "No prices yet." : "No costs yet."}
    />
  );
}
