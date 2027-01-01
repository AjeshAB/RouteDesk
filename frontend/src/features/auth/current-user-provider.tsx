"use client";

import { createContext, useContext, type ReactNode } from "react";

import type { CurrentUserResponse } from "@/lib/api/generated";
import { can, type Permission } from "@/lib/auth/permissions";

const CurrentUserContext = createContext<CurrentUserResponse | null>(null);

/** Makes the signed-in person available to every component below it. */
export function CurrentUserProvider({
  user,
  children,
}: {
  user: CurrentUserResponse;
  children: ReactNode;
}) {
  return (
    <CurrentUserContext.Provider value={user}>
      {children}
    </CurrentUserContext.Provider>
  );
}

/** The signed-in person. Only works inside a portal page. */
export function useCurrentUser(): CurrentUserResponse {
  const user = useContext(CurrentUserContext);
  if (!user) throw new Error("useCurrentUser needs a CurrentUserProvider");
  return user;
}

/** Whether to show something that needs `permission`. */
export function useCan(permission: Permission): boolean {
  return can(useCurrentUser(), permission);
}
