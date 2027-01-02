"use client";

import { Pencil } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import type { BillingProfile } from "@/lib/api/generated";

import { useDeleteBillingProfile } from "./use-delete-billing-profile";

/** One billing profile. */
export function BillingProfileCard({
  profile,
  canEdit,
  onEdit,
}: {
  profile: BillingProfile;
  canEdit: boolean;
  onEdit: () => void;
}) {
  const removal = useDeleteBillingProfile(profile.id);
  return (
    <li className="border-line flex flex-wrap items-start justify-between gap-3 border-t pt-3">
      <div className="min-w-0">
        <p className="flex items-center gap-2 font-semibold">
          {profile.legal_name}
          {profile.rules.is_default && <Badge tone="info">Default</Badge>}
        </p>
        <p className="text-ink-muted text-sm">
          {[profile.tax_number, profile.city, profile.currency]
            .filter(Boolean)
            .join(", ")}
        </p>
        <p className="break-words">{profile.invoice_emails.join(", ")}</p>
      </div>
      {canEdit && (
        <div className="flex gap-2">
          <Button
            icon={Pencil}
            onClick={onEdit}
            aria-label={`Edit billing profile ${profile.legal_name}`}
          >
            Edit
          </Button>
          <DeleteButton
            noun="billing profile"
            name={profile.legal_name}
            removal={removal}
          >
            A profile that a location or an invoice uses cannot be deleted.
          </DeleteButton>
        </div>
      )}
    </li>
  );
}
