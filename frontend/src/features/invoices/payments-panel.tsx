"use client";

import { Banknote } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { Panel } from "@/components/ui/panel";
import type { InvoiceDetails } from "@/lib/api/generated";

import { PaymentDialog } from "./payment-dialog";
import { PaymentRow } from "./payment-row";

/** What was paid for an invoice. */
export function PaymentsPanel({
  invoice,
  canEdit,
}: {
  invoice: InvoiceDetails;
  canEdit: boolean;
}) {
  const [isAdding, setIsAdding] = useState(false);
  return (
    <Panel
      title="Payments"
      actions={
        canEdit &&
        invoice.open > 0 && (
          <Button icon={Banknote} onClick={() => setIsAdding(true)}>
            Record payment
          </Button>
        )
      }
    >
      {invoice.payments.length === 0 ? (
        <p className="text-ink-muted">Nothing was paid yet.</p>
      ) : (
        <ul className="flex flex-col gap-3">
          {invoice.payments.map((payment) => (
            <PaymentRow
              key={payment.id}
              payment={payment}
              currency={invoice.currency}
              canEdit={canEdit}
            />
          ))}
        </ul>
      )}
      {isAdding && (
        <PaymentDialog invoice={invoice} onClose={() => setIsAdding(false)} />
      )}
    </Panel>
  );
}
