import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { AlertList } from "@/features/alerts/alert-list";

export const metadata: Metadata = { title: "Alerts" };

/** What the signed-in person was told about. */
export default function AlertsPage() {
  return (
    <>
      <PageHeader
        title="Alerts"
        description="What needs your attention. The alert rules decide who is told."
      />
      <AlertList />
    </>
  );
}
