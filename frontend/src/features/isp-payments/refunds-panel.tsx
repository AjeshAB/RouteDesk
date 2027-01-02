"use client";

import { Plus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import type { IspPaymentDetails, IspRefund } from "@/lib/api/generated";

import { RefundDialog } from "./refund-dialog";
import { RefundRow } from "./refund-row";

/** What was asked back for a payment. */
export function RefundsPanel({ payment }: { payment: IspPaymentDetails }) {
  const canRefund = useCan("isp_payments.refund");
  const [editing, setEditing] = useState<IspRefund | "new" | null>(null);
  return (
    <Panel
      title="Refunds"
      actions={
        canRefund && (
          <Button icon={Plus} onClick={() => setEditing("new")}>
            Add refund
          </Button>
        )
      }
    >
      {payment.refunds.length === 0 ? (
        <p className="text-ink-muted">Nothing was asked back.</p>
      ) : (
        <ul className="flex flex-col gap-3">
          {payment.refunds.map((refund) => (
            <RefundRow
              key={refund.id}
              refund={refund}
              canEdit={canRefund}
              onEdit={() => setEditing(refund)}
            />
          ))}
        </ul>
      )}
      {editing && (
        <RefundDialog
          payment={payment}
          refund={editing === "new" ? undefined : editing}
          onClose={() => setEditing(null)}
        />
      )}
    </Panel>
  );
}
