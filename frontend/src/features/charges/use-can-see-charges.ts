import { useCan } from "@/features/auth/current-user-provider";

/** Whether someone may see what customers pay, what ISPs cost, or both. */
export function useCanSeeCharges(): boolean {
  const canSeePrices = useCan("charges.view");
  const canSeeCosts = useCan("charges.view_costs");
  return canSeePrices || canSeeCosts;
}
