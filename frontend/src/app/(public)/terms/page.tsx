import type { Metadata } from "next";

import { termsFor } from "@/features/public-site/policies/terms";
import { PolicyPage } from "@/features/public-site/policy-page";
import { getSiteDetails } from "@/features/public-site/site-details.server";

export const metadata: Metadata = { title: "Terms and conditions" };

/** The terms and conditions page. */
export default function TermsPage() {
  const details = getSiteDetails();
  return (
    <PolicyPage policy={termsFor(details)} href="/terms" details={details} />
  );
}
