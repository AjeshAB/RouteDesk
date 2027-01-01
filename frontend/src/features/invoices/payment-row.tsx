"use client";

import { DeleteButton } from "@/components/ui/delete-button";
import { PAYMENT_METHODS } from "@/features/payment-methods/payment-methods";
import type { Payment } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";

import { useDeletePayment } from "./use-delete-payment";

/** One payment. */
export function PaymentRow({
  payment,
  currency,
  canEdit,
}: {
  payment: Payment;
  currency: string;
  canEdit: boolean;
}) {
  const removal = useDeletePayment(payment.id);
  const amount = formatMoney(payment.amount, currency);
  return (
    <li className="border-line flex flex-wrap items-start justify-between gap-3 border-t pt-3">
      <div>
        <p className="font-semibold">{amount}</p>
        <p className="text-ink-muted text-sm">
          {[
            formatDate(payment.paid_on),
            PAYMENT_METHODS[payment.method],
            payment.reference,
            payment.withheld &&
              `${formatMoney(payment.withheld, currency)} income tax held back`,
          ]
            .filter(Boolean)
            .join(", ")}
        </p>
        {payment.note && <p>{payment.note}</p>}
      </div>
      {canEdit && (
        <DeleteButton
          noun="payment"
          name={`payment of ${amount}`}
          removal={removal}
        >
          Use this for payments that were entered by mistake. The history keeps
          them.
        </DeleteButton>
      )}
    </li>
  );
}
