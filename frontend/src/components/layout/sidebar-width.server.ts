import "server-only";

import { cookies } from "next/headers";

import { SIDEBAR_COOKIE, SLIM } from "./sidebar-width";

/** Whether this person folded the menu to its icons. */
export async function isSidebarSlim(): Promise<boolean> {
  return (await cookies()).get(SIDEBAR_COOKIE)?.value === SLIM;
}
