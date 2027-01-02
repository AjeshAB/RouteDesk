import "server-only";

import { headers } from "next/headers";
import { redirect } from "next/navigation";
import { cache } from "react";

import {
  currentUser,
  type CurrentUserResponse,
  type Portal,
} from "@/lib/api/generated";
import { createClient } from "@/lib/api/generated/client";

import { homeFor } from "./portal-home";

/** Calls the API directly, because the browser's proxy does not apply here. */
const serverClient = createClient({
  baseUrl: process.env.API_URL ?? "http://127.0.0.1:8080",
  cache: "no-store",
});

/**
 * Loads the signed-in person, or null. Runs once per page load however many
 * components ask.
 */
export const getCurrentUser = cache(
  async (): Promise<CurrentUserResponse | null> => {
    const cookie = (await headers()).get("cookie");
    if (!cookie) return null;
    const { data, error, response } = await currentUser({
      client: serverClient,
      headers: { cookie },
    });
    if (data) return data;
    if (response?.status === 401) return null;
    // Do not send people to the login page because the API is down.
    throw new Error("The API could not be reached.", { cause: error });
  },
);

/** Sends anyone who does not belong in this portal to the right place. */
export async function requirePortal(
  portal: Portal,
): Promise<CurrentUserResponse> {
  const user = await getCurrentUser();
  if (!user) redirect("/login");
  if (
    user.must_change_password ||
    user.must_set_up_two_factor ||
    user.portal !== portal
  ) {
    redirect(homeFor(user));
  }
  return user;
}
