import type { AlertOwner, AlertOwnerKind } from "@/lib/api/generated";

/** The record whose rules are shown, the way the API asks for it. */
export function ownerQuery(owner: AlertOwner): {
  owner_kind: AlertOwnerKind;
  owner_id?: string;
} {
  return { owner_kind: owner.kind, owner_id: owner.id ?? undefined };
}
