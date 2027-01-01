import type { ReactNode } from "react";

import { CurrentUserProvider } from "@/features/auth/current-user-provider";
import type { CurrentUserResponse } from "@/lib/api/generated";

import { Sidebar } from "./sidebar";
import { isSidebarSlim } from "./sidebar-width.server";
import { TopBar } from "./top-bar";

/** The frame around every signed-in page, shared by both portals. */
export async function PortalShell({
  user,
  children,
}: {
  user: CurrentUserResponse;
  children: ReactNode;
}) {
  const isSlim = await isSidebarSlim();
  return (
    <CurrentUserProvider user={user}>
      <div className="flex min-h-screen flex-col gap-4 p-3 lg:flex-row lg:items-start">
        <Sidebar startsSlim={isSlim} />
        <div className="flex min-w-0 flex-1 flex-col gap-4">
          <TopBar />
          <main className="flex flex-col gap-4 pb-6">{children}</main>
        </div>
      </div>
    </CurrentUserProvider>
  );
}
