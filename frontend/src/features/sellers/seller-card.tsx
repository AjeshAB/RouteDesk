"use client";

import { Pencil } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import type { Seller } from "@/lib/api/generated";

import { useDeleteSeller } from "./use-delete-seller";

/** One of our companies. */
export function SellerCard({
  seller,
  canEdit,
  onEdit,
}: {
  seller: Seller;
  canEdit: boolean;
  onEdit: () => void;
}) {
  const removal = useDeleteSeller(seller.id);
  return (
    <li className="border-line flex flex-wrap items-start justify-between gap-3 border-t pt-3">
      <div className="min-w-0">
        <p className="flex items-center gap-2 font-semibold">
          {seller.legal_name}
          {seller.is_default && <Badge tone="info">Default</Badge>}
        </p>
        <p className="text-ink-muted text-sm">
          {[seller.tax_number ?? "No tax number", seller.city]
            .filter(Boolean)
            .join(", ")}
        </p>
      </div>
      {canEdit && (
        <div className="flex gap-2">
          <Button
            icon={Pencil}
            onClick={onEdit}
            aria-label={`Edit ${seller.legal_name}`}
          >
            Edit
          </Button>
          <DeleteButton
            noun="company"
            name={seller.legal_name}
            removal={removal}
          >
            A company that is named on an invoice cannot be deleted.
          </DeleteButton>
        </div>
      )}
    </li>
  );
}
