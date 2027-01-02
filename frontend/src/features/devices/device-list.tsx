"use client";

import { LogOut } from "lucide-react";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { useCan } from "@/features/auth/current-user-provider";
import type { DeviceResponse } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { describeDevice } from "./describe-device";
import { useDevices, useRevokeDevice } from "./use-devices";

/** Every device that is logged in, with a way to log it out. */
export function DeviceList() {
  const [search, setSearch] = useState("");
  const [page, setPage] = useState(1);
  const devices = useDevices({
    search: useDebouncedValue(search) || undefined,
    page,
  });
  const revoke = useRevokeDevice();
  const canRevoke = useCan("devices.revoke");
  const [toRevoke, setToRevoke] = useState<DeviceResponse | null>(null);

  const columns: Column<DeviceResponse>[] = [
    {
      header: "User",
      render: (device) => (
        <>
          <span className="font-semibold">{device.user_name}</span>
          <span className="text-ink-muted block text-sm">
            {device.user_email}
          </span>
        </>
      ),
    },
    { header: "Roles", render: (device) => device.role_names.join(", ") },
    {
      header: "Device",
      render: (device) => (
        <>
          {describeDevice(device.user_agent)}
          <span className="text-ink-muted block text-sm">{device.ip}</span>
        </>
      ),
    },
    {
      header: "Logged in",
      render: (device) => (
        <>
          {formatDateTime(device.logged_in_at)}
          <span className="text-ink-muted block text-sm">
            {device.used_two_factor ? "With a code" : "With a password"}
          </span>
        </>
      ),
    },
    {
      header: "Last active",
      render: (device) =>
        device.is_online ? (
          <Badge tone="good">Online</Badge>
        ) : (
          formatDateTime(device.last_active_at)
        ),
    },
    {
      header: "Actions",
      render: (device) => {
        if (device.is_current) return <Badge tone="info">This device</Badge>;
        return (
          canRevoke && (
            <Button
              icon={LogOut}
              look="quiet"
              aria-label={`Log out ${device.user_name}, ${describeDevice(device.user_agent)}`}
              onClick={() => {
                revoke.reset();
                setToRevoke(device);
              }}
            >
              Log out
            </Button>
          )
        );
      },
    },
  ];

  return (
    <Panel>
      {/* As a row, because the box would grow in a column. */}
      <div className="flex">
        <SearchInput
          label="Search by name, email or IP address"
          value={search}
          onChange={(value) => {
            setSearch(value);
            setPage(1);
          }}
        />
      </div>
      {devices.isPending && <Loading />}
      <ErrorAlert error={devices.error} />
      {devices.data && (
        <>
          <DataTable
            caption="Logged-in devices"
            columns={columns}
            rows={devices.data.items}
            rowKey={(device) => device.id}
            emptyMessage="No devices match."
          />
          <Pagination
            page={devices.data.page}
            pageSize={devices.data.page_size}
            total={devices.data.total}
            onChange={setPage}
          />
        </>
      )}
      {toRevoke && (
        <ConfirmDialog
          title="Log out this device?"
          confirmLabel="Log out device"
          isBusy={revoke.isPending}
          error={revoke.error}
          onClose={() => setToRevoke(null)}
          onConfirm={() =>
            revoke.mutate(toRevoke.id, { onSuccess: () => setToRevoke(null) })
          }
        >
          <p>
            {toRevoke.user_name} is logged out of{" "}
            {describeDevice(toRevoke.user_agent)} straight away. They can log in
            again with their password.
          </p>
        </ConfirmDialog>
      )}
    </Panel>
  );
}
