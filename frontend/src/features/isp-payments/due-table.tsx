"use client";

import { Banknote, CircleMinus } from "lucide-react";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DataTable, type Column } from "@/components/ui/data-table";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import type { IspDue } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";
import { formatPeriod } from "@/lib/format/period";
import { plural } from "@/lib/format/plural";

import { dueKey, duePlace, whyNotTogether } from "./due-selection";
import { RecordPaymentDialog } from "./record-payment-dialog";
import { WaiveDialog } from "./waive-dialog";

interface DueTableProps {
  dues: IspDue[];
  emptyMessage: string;
  /** Leaves out the ISP and the place, for the page of a link. */
  isForLink?: boolean;
}

/** What has to be paid. Ticked rows are paid together. */
export function DueTable({
  dues,
  emptyMessage,
  isForLink = false,
}: DueTableProps) {
  const canCreate = useCan("isp_payments.create");
  const canOpenLinks = useCan("links.view");
  const [keys, setKeys] = useState<string[]>([]);
  const [open, setOpen] = useState<"payment" | "waiver" | null>(null);
  // Rows of another page or filter are no longer ticked.
  const ticked = dues.filter((due) => keys.includes(dueKey(due)));
  const problem = whyNotTogether(ticked);

  function finish() {
    setOpen(null);
    setKeys([]);
  }

  const place = (due: IspDue) => (
    <span className="text-ink-muted block text-sm">
      {canOpenLinks && due.link_id ? (
        <TextLink href={`/operations/links/${due.link_id}`}>
          {duePlace(due)}
        </TextLink>
      ) : (
        duePlace(due)
      )}
    </span>
  );
  const columns: Column<IspDue>[] = [
    {
      header: "Pay by",
      render: (due) => (
        <span className="flex flex-wrap items-center gap-2">
          {formatDate(due.due_on)}
          {due.is_overdue && <Badge tone="bad">Late</Badge>}
        </span>
      ),
    },
    ...(isForLink
      ? []
      : [
          {
            header: "ISP",
            render: (due: IspDue) => (
              <>
                {due.isp_name ?? "No ISP"}
                <span className="text-ink-muted block text-sm">
                  {due.project_name}
                </span>
              </>
            ),
          },
        ]),
    {
      header: "For",
      render: (due) => (
        <>
          <span className="flex flex-wrap items-center gap-2">
            {due.description}
            {due.is_first && <Badge tone="info">First payment</Badge>}
          </span>
          {!isForLink && place(due)}
        </>
      ),
    },
    {
      header: "Period",
      render: (due) => formatPeriod(due.period_start, due.period_end),
    },
    {
      header: "Amount",
      render: (due) => (
        <>
          {formatMoney(due.net + due.tax, due.currency)}
          {due.tax > 0 && (
            <span className="text-ink-muted block text-sm">
              {formatMoney(due.net, due.currency)} before tax
            </span>
          )}
        </>
      ),
    },
  ];
  return (
    <>
      <DataTable
        caption="What ISPs have to be paid"
        columns={columns}
        rows={dues}
        rowKey={dueKey}
        emptyMessage={emptyMessage}
        selection={
          canCreate
            ? {
                keys,
                nameOf: (due) =>
                  `${due.description}, ${duePlace(due)}, ${formatDate(due.due_on)}`,
                onChange: setKeys,
              }
            : undefined
        }
      />
      {canCreate && dues.length > 0 && (
        <div className="bg-panel sticky bottom-0 flex flex-wrap items-center gap-3 py-3">
          <Button
            icon={Banknote}
            look="primary"
            disabled={ticked.length === 0 || problem !== null}
            onClick={() => setOpen("payment")}
          >
            Record payment
          </Button>
          <Button
            icon={CircleMinus}
            disabled={ticked.length === 0}
            onClick={() => setOpen("waiver")}
          >
            Nothing to pay
          </Button>
          <p role="status" className="text-ink-muted">
            {ticked.length === 0
              ? "Tick what you paid."
              : (problem ?? `${plural(ticked.length, "item")} ticked.`)}
          </p>
        </div>
      )}
      {open === "payment" && (
        <RecordPaymentDialog
          dues={ticked}
          onClose={() => setOpen(null)}
          onRecorded={finish}
        />
      )}
      {open === "waiver" && (
        <WaiveDialog
          dues={ticked}
          onClose={() => setOpen(null)}
          onWaived={finish}
        />
      )}
    </>
  );
}
