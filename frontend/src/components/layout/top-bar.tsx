"use client";

import { LogOut } from "lucide-react";
import Link from "next/link";

import { AlertBell } from "@/features/alerts/alert-bell";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import { useLogout } from "@/features/auth/use-logout";
import { SearchButton } from "@/features/search/search-button";
import { ThemeSwitch } from "@/features/theme/theme-switch";
import { Button } from "@/components/ui/button";

/** Shows who is signed in, with their account actions. */
export function TopBar() {
  const user = useCurrentUser();
  const logout = useLogout();
  return (
    <header className="rounded-panel border-line bg-panel flex flex-wrap items-center justify-end gap-x-4 gap-y-2 border px-4 py-2">
      <span className="mr-auto flex min-w-0 items-center gap-3">
        <span
          aria-hidden
          className="bg-brand-soft text-brand-dark grid size-10 shrink-0 place-items-center rounded-full font-bold"
        >
          {user.full_name.charAt(0).toUpperCase()}
        </span>
        <span className="min-w-0 leading-tight">
          <strong className="block truncate">{user.full_name}</strong>
          <span className="text-ink-muted block truncate text-sm">
            {user.role_names.join(", ")}
          </span>
        </span>
      </span>
      <SearchButton />
      <ThemeSwitch />
      {user.portal === "operations" && <AlertBell />}
      <Link
        href="/change-password"
        className="text-ink-soft inline-flex min-h-11 items-center font-medium underline-offset-4 hover:underline"
      >
        Change password
      </Link>
      <Button isBusy={logout.isPending} onClick={() => logout.mutate()}>
        <LogOut size={18} aria-hidden />
        Log out
      </Button>
    </header>
  );
}
