import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { IspPaymentsTabs } from "@/features/isp-payments/isp-payments-tabs";

export const metadata: Metadata = { title: "ISP payments" };

/** What ISPs have to be paid, were paid and pay back. */
export default function IspPaymentsPage() {
  return (
    <RequirePermission permission="isp_payments.view">
      <PageHeader
        title="ISP payments"
        description="What internet providers have to be paid, and what they were paid."
      />
      <IspPaymentsTabs />
    </RequirePermission>
  );
}
