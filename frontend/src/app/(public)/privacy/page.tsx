import type { Metadata } from "next";

import { privacyFor } from "@/features/public-site/policies/privacy";
import { PolicyPage } from "@/features/public-site/policy-page";
import { getSiteDetails } from "@/features/public-site/site-details.server";

export const metadata: Metadata = { title: "Privacy policy" };

/** The privacy policy page. */
export default function PrivacyPage() {
  const details = getSiteDetails();
  return (
    <PolicyPage
      policy={privacyFor(details)}
      href="/privacy"
      details={details}
    />
  );
}
