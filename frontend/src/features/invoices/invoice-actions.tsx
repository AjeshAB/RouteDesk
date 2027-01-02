"use client";

import { ReceiptText, Send } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import { DeleteButton } from "@/components/ui/delete-button";
import { useCan } from "@/features/auth/current-user-provider";
import type { InvoiceDetails } from "@/lib/api/generated";

import { CreditDialog } from "./credit-dialog";
import { useDeleteDraft } from "./use-delete-draft";
import { useIssueInvoice } from "./use-issue-invoice";

/** What staff can do with an invoice: issue or delete a draft, take one back. */
export function InvoiceActions({ invoice }: { invoice: InvoiceDetails }) {
  const router = useRouter();
  const canEdit = useCan("customer_invoices.edit");
  const issue = useIssueInvoice(invoice.id);
  const removal = useDeleteDraft(invoice.id);
  const [open, setOpen] = useState<"issue" | "credit" | null>(null);
  if (!canEdit || invoice.kind === "credit_note") return null;

  if (invoice.status === "draft") {
    return (
      <>
        <DeleteButton
          noun="draft"
          name={`the draft for ${invoice.buyer_name}`}
          removal={removal}
          onDeleted={() => router.push("/operations/invoices")}
        >
          What is on it is still due, so a new draft is made within the hour
          with the prices of that moment. To stop it, end the price first.
        </DeleteButton>
        <Button icon={Send} look="primary" onClick={() => setOpen("issue")}>
          Issue invoice
        </Button>
        {open === "issue" && (
          <ConfirmDialog
            title="Issue this invoice?"
            confirmLabel="Issue invoice"
            isBusy={issue.isPending}
            error={issue.error}
            onClose={() => setOpen(null)}
            onConfirm={() =>
              issue.mutate(undefined, { onSuccess: () => setOpen(null) })
            }
          >
            <p>
              It gets a number and today&apos;s date, and the customer can see
              it. It cannot be changed afterwards, only taken back with a credit
              note.
            </p>
          </ConfirmDialog>
        )}
      </>
    );
  }
  if (invoice.status === "credited") return null;
  return (
    <>
      <Button icon={ReceiptText} onClick={() => setOpen("credit")}>
        Credit note
      </Button>
      {open === "credit" && (
        <CreditDialog
          invoice={invoice}
          onClose={() => setOpen(null)}
          onCreated={(id) => router.push(`/operations/invoices/${id}`)}
        />
      )}
    </>
  );
}
