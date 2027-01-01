import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { DeviceList } from "@/features/devices/device-list";

export const metadata: Metadata = { title: "Logged-in devices" };

/** Devices that are logged in, across all users. */
export default function DevicesPage() {
  return (
    <RequirePermission permission="devices.view">
      <PageHeader
        title="Logged-in devices"
        description="Every open login. Logging a device out takes effect at once."
      />
      <DeviceList />
    </RequirePermission>
  );
}
