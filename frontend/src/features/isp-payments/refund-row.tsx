"use client";

import { Pencil } from "lucide-react";

import { Button } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import type { IspRefund } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";

import { RefundStatusBadge } from "./refund-status";
import { useDeleteIspRefund } from "./use-delete-isp-refund";

/** One refund of a payment. */
export function RefundRow({
  refund,
  canEdit,
  onEdit,
}: {
  refund: IspRefund;
  canEdit: boolean;
  onEdit: () => void;
}) {
  const removal = useDeleteIspRefund(refund.id);
  const amount = formatMoney(refund.amount, refund.currency);
  return (
    <li className="border-line flex flex-wrap items-start justify-between gap-3 border-t pt-3">
      <div>
        <p className="flex flex-wrap items-center gap-2 font-semibold">
          {amount} <RefundStatusBadge status={refund.status} />
        </p>
        <p className="text-ink-muted text-sm">
          {[
            `${refund.description}, ${refund.place}`,
            `asked for on ${formatDate(refund.requested_on)}`,
            refund.settled_on &&
              `${refund.status} on ${formatDate(refund.settled_on)}`,
            refund.reference,
          ]
            .filter(Boolean)
            .join(", ")}
        </p>
        <p>{refund.reason}</p>
      </div>
      {canEdit && (
        <div className="flex gap-2">
          <Button
            icon={Pencil}
            aria-label={`Edit refund of ${amount}`}
            onClick={onEdit}
          >
            Edit
          </Button>
          <DeleteButton
            noun="refund"
            name={`refund of ${amount}`}
            removal={removal}
          >
            Use this for refunds that were entered by mistake. The history keeps
            them.
          </DeleteButton>
        </div>
      )}
    </li>
  );
}
