"use client";

import { Plus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import type { Seller } from "@/lib/api/generated";

import { SellerCard } from "./seller-card";
import { SellerDialog } from "./seller-dialog";
import { useSellers } from "./use-sellers";

/** Our own companies, which send the invoices. */
export function SellersPanel() {
  const sellers = useSellers();
  const canEdit = useCan("settings.edit");
  const [editing, setEditing] = useState<Seller | "new" | null>(null);
  return (
    <Panel
      title="Your company"
      description="Who invoices come from. Add one for each tax registration."
      actions={
        canEdit && (
          <Button icon={Plus} onClick={() => setEditing("new")}>
            Add company
          </Button>
        )
      }
    >
      <ErrorAlert error={sellers.error} />
      {sellers.isPending && <Loading />}
      {sellers.data?.length === 0 && (
        <p className="text-ink-muted">
          Add your company first. No invoice can be made without it.
        </p>
      )}
      {sellers.data && sellers.data.length > 0 && (
        <ul className="flex flex-col gap-3">
          {sellers.data.map((seller) => (
            <SellerCard
              key={seller.id}
              seller={seller}
              canEdit={canEdit}
              onEdit={() => setEditing(seller)}
            />
          ))}
        </ul>
      )}
      {editing && (
        <SellerDialog
          seller={editing === "new" ? undefined : editing}
          onClose={() => setEditing(null)}
        />
      )}
    </Panel>
  );
}
