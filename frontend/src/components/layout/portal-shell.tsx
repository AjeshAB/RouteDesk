import type { ReactNode } from "react";

import { CurrentUserProvider } from "@/features/auth/current-user-provider";
import { isMiniWallShown } from "@/features/noc-wall/mini-wall-state.server";
import type { CurrentUserResponse } from "@/lib/api/generated";

import { PortalFrame } from "./portal-frame";
import { isSubMenuHidden } from "./sub-menu-state.server";

/** The frame around every signed-in page, shared by both portals. */
export async function PortalShell({
  user,
  children,
}: {
  user: CurrentUserResponse;
  children: ReactNode;
}) {
  return (
    <CurrentUserProvider user={user}>
      <PortalFrame
        startsHidden={await isSubMenuHidden()}
        startsWithMiniWall={await isMiniWallShown()}
      >
        {children}
      </PortalFrame>
    </CurrentUserProvider>
  );
}
