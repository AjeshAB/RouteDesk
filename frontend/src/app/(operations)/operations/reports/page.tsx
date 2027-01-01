import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { FinanceReport } from "@/features/reports/finance-report";

export const metadata: Metadata = { title: "Reports" };

/** Income, costs and margin over a time. */
export default function ReportsPage() {
  return (
    <RequirePermission permission="reports.view">
      <FinanceReport />
    </RequirePermission>
  );
}
