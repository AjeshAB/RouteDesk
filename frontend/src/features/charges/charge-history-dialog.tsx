"use client";

import { X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";
import { HistoryList } from "@/features/history/history-list";

interface ChargeHistoryDialogProps {
  /** The project, location or link. */
  ownerId: string;
  canSeePrices: boolean;
  canSeeCosts: boolean;
  onClose: () => void;
}

/** Who changed prices and costs. Apart from the page's history, which more
 * people can read. */
export function ChargeHistoryDialog({
  ownerId,
  canSeePrices,
  canSeeCosts,
  onClose,
}: ChargeHistoryDialogProps) {
  return (
    <Dialog title="History of prices and costs" onClose={onClose}>
      <div className="flex flex-col gap-5">
        {canSeePrices && (
          <section className="flex flex-col gap-3">
            <h3 className="font-semibold">Prices</h3>
            <HistoryList entityType="price" id={ownerId} />
          </section>
        )}
        {canSeeCosts && (
          <section className="flex flex-col gap-3">
            <h3 className="font-semibold">Costs</h3>
            <HistoryList entityType="cost" id={ownerId} />
          </section>
        )}
        <div className="flex justify-end">
          <Button icon={X} onClick={onClose}>
            Close
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
