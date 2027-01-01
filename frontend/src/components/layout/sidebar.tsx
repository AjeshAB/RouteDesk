"use client";

import { Menu, X } from "lucide-react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { Fragment, useState } from "react";

import { useCurrentUser } from "@/features/auth/current-user-provider";
import { PinnedViews } from "@/features/ticket-views/pinned-views";
import { classNames } from "@/lib/class-names";

import { Logo } from "./logo";
import { navigationFor } from "./navigation";

/** The portal's menu. On narrow screens it folds behind a button. */
export function Sidebar() {
  const user = useCurrentUser();
  const pathname = usePathname();
  const [isOpen, setIsOpen] = useState(false);
  const Icon = isOpen ? X : Menu;

  /** The home page is a prefix of every other page, so it must match exactly. */
  const isCurrent = (href: string) =>
    href === `/${user.portal}` ? pathname === href : pathname.startsWith(href);

  return (
    <aside className="rounded-panel border-line bg-panel border p-3 lg:sticky lg:top-3 lg:min-h-[calc(100vh-1.5rem)] lg:w-60 lg:shrink-0">
      <div className="flex items-center justify-between px-2 py-1.5">
        <Logo
          caption={
            user.portal === "customer" ? "Customer portal" : "Operations"
          }
        />
        <button
          type="button"
          aria-expanded={isOpen}
          aria-label="Menu"
          onClick={() => setIsOpen(!isOpen)}
          className="rounded-control grid size-11 place-items-center lg:hidden"
        >
          <Icon aria-hidden />
        </button>
      </div>
      <nav
        aria-label="Main"
        className={classNames(
          "border-line mt-3 flex-col gap-3 border-t pt-3 lg:flex",
          isOpen ? "flex" : "hidden",
        )}
      >
        {navigationFor(user).map((group) => (
          <div key={group.label} className="flex flex-col gap-0.5">
            <span className="text-ink-muted px-3 py-1 text-sm">
              {group.label}
            </span>
            {group.items.map((item) => (
              <Fragment key={item.href}>
                <Link
                  href={item.href}
                  aria-current={isCurrent(item.href) ? "page" : undefined}
                  onClick={() => setIsOpen(false)}
                  className="rounded-control text-ink-soft hover:bg-well aria-[current=page]:bg-ink flex min-h-11 items-center gap-3 px-3 font-medium aria-[current=page]:text-white"
                >
                  <item.icon size={18} aria-hidden />
                  {item.label}
                </Link>
                {item.href === "/operations/tickets" && (
                  <PinnedViews onOpen={() => setIsOpen(false)} />
                )}
              </Fragment>
            ))}
          </div>
        ))}
      </nav>
    </aside>
  );
}
