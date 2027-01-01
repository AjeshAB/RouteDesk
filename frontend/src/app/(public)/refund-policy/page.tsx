import type { Metadata } from "next";

import { refundFor } from "@/features/public-site/policies/refund";
import { PolicyPage } from "@/features/public-site/policy-page";
import { getSiteDetails } from "@/features/public-site/site-details.server";

export const metadata: Metadata = { title: "Refund and cancellation" };

/** The refund and cancellation page. */
export default function RefundPolicyPage() {
  const details = getSiteDetails();
  return (
    <PolicyPage
      policy={refundFor(details)}
      href="/refund-policy"
      details={details}
    />
  );
}
