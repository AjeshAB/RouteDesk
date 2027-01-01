"use client";

import { DeleteButton } from "@/components/ui/delete-button";
import type { Charge } from "@/lib/api/generated";

import { useDeleteCharge } from "./use-delete-charge";

/** Removes a charge after asking. */
export function DeleteChargeButton({ charge }: { charge: Charge }) {
  const removal = useDeleteCharge(charge.id);
  return (
    <DeleteButton
      noun={charge.side === "customer" ? "price" : "cost"}
      name={charge.description ?? charge.type_name}
      removal={removal}
    >
      Use this for mistakes. To stop a charge, edit it and fill in its last day.
    </DeleteButton>
  );
}
