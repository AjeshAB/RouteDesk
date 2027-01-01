import "server-only";

import { cookies } from "next/headers";

import { HIDDEN, SUB_MENU_COOKIE } from "./sub-menu-state";

/** Whether this person hid the second bar of the menu. */
export async function isSubMenuHidden(): Promise<boolean> {
  return (await cookies()).get(SUB_MENU_COOKIE)?.value === HIDDEN;
}
