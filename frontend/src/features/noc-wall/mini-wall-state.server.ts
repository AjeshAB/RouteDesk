import "server-only";

import { cookies } from "next/headers";

import { MINI_WALL_COOKIE, SHOWN } from "./mini-wall-state";

/** Whether this person left the small wall open beside the pages. */
export async function isMiniWallShown(): Promise<boolean> {
  return (await cookies()).get(MINI_WALL_COOKIE)?.value === SHOWN;
}
