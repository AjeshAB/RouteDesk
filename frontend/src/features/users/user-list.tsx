"use client";

import Link from "next/link";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { Select } from "@/components/ui/select";
import { useRoles } from "@/features/roles/use-roles";
import type { User } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { useUsers } from "./use-users";

const COLUMNS: Column<User>[] = [
  {
    header: "User",
    render: (user) => (
      <>
        <Link
          href={`/operations/users/${user.id}`}
          className="text-brand font-semibold underline-offset-4 hover:underline"
        >
          {user.full_name}
        </Link>
        <span className="text-ink-muted block text-sm">{user.email}</span>
      </>
    ),
  },
  {
    header: "Roles",
    render: (user) => (
      <span className="flex flex-wrap gap-1.5">
        {user.roles.map((role) => (
          <Badge
            key={role.id}
            tone={role.portal === "customer" ? "brand" : "neutral"}
          >
            {role.name}
          </Badge>
        ))}
      </span>
    ),
  },
  {
    header: "Status",
    render: (user) =>
      user.is_active ? (
        <Badge tone="good">Active</Badge>
      ) : (
        <Badge tone="bad">Deactivated</Badge>
      ),
  },
  {
    header: "Last login",
    render: (user) => formatDateTime(user.last_login_at),
  },
];

/** All users, with search and filters. */
export function UserList() {
  const [search, setSearch] = useState("");
  const [roleId, setRoleId] = useState("");
  const [status, setStatus] = useState("");
  const [page, setPage] = useState(1);
  const roles = useRoles();
  const users = useUsers({
    search: useDebouncedValue(search) || undefined,
    role_id: roleId || undefined,
    is_active: status ? status === "active" : undefined,
    page,
  });

  /** Applies a filter and returns to the first page, where its results start. */
  function filter(apply: (value: string) => void) {
    return (value: string) => {
      apply(value);
      setPage(1);
    };
  }

  return (
    <Panel>
      <div className="flex flex-wrap gap-3">
        <SearchInput
          label="Search by name or email"
          value={search}
          onChange={filter(setSearch)}
        />
        <Select
          aria-label="Role"
          className="sm:max-w-52"
          value={roleId}
          onChange={(event) => filter(setRoleId)(event.target.value)}
        >
          <option value="">All roles</option>
          {roles.data?.map((role) => (
            <option key={role.id} value={role.id}>
              {role.name}
            </option>
          ))}
        </Select>
        <Select
          aria-label="Status"
          className="sm:max-w-44"
          value={status}
          onChange={(event) => filter(setStatus)(event.target.value)}
        >
          <option value="">Any status</option>
          <option value="active">Active</option>
          <option value="deactivated">Deactivated</option>
        </Select>
      </div>
      {users.isPending && <Loading />}
      <ErrorAlert error={users.error} />
      {users.data && (
        <>
          <DataTable
            caption="Users"
            columns={COLUMNS}
            rows={users.data.items}
            rowKey={(user) => user.id}
            emptyMessage="No users match."
          />
          <Pagination
            page={users.data.page}
            pageSize={users.data.page_size}
            total={users.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
