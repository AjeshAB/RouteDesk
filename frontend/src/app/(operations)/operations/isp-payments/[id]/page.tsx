import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { IspPaymentPage } from "@/features/isp-payments/isp-payment-page";

export const metadata: Metadata = { title: "ISP payment" };

/** Opens one payment to an ISP. */
export default async function IspPaymentDetailPage({
  params,
}: PageProps<"/operations/isp-payments/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="isp_payments.view">
      <IspPaymentPage id={id} />
    </RequirePermission>
  );
}
