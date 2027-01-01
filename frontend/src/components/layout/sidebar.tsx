"use client";

import { Menu, PanelLeftClose, PanelLeftOpen, X } from "lucide-react";
import { usePathname } from "next/navigation";
import { Fragment, useState } from "react";

import { useCurrentUser } from "@/features/auth/current-user-provider";
import { PinnedViews } from "@/features/ticket-views/pinned-views";
import { classNames } from "@/lib/class-names";
import { savePreference } from "@/lib/save-preference";

import { Logo } from "./logo";
import { navigationFor } from "./navigation";
import { SidebarLink } from "./sidebar-link";
import { SIDEBAR_COOKIE, SLIM } from "./sidebar-width";

/**
 * The portal's menu. On wide screens it can be folded to its icons, and on
 * narrow ones it hides behind a button.
 */
export function Sidebar({ startsSlim }: { startsSlim: boolean }) {
  const user = useCurrentUser();
  const pathname = usePathname();
  const [isOpen, setIsOpen] = useState(false);
  const [isSlim, setIsSlim] = useState(startsSlim);
  const MenuIcon = isOpen ? X : Menu;
  const FoldIcon = isSlim ? PanelLeftOpen : PanelLeftClose;
  const close = () => setIsOpen(false);

  /** The home page is a prefix of every other page, so it must match exactly. */
  const isCurrent = (href: string) =>
    href === `/${user.portal}` ? pathname === href : pathname.startsWith(href);

  const toggleSlim = () => {
    savePreference(SIDEBAR_COOKIE, isSlim ? "full" : SLIM);
    setIsSlim(!isSlim);
  };

  return (
    <aside
      className={classNames(
        "rounded-panel border-line bg-panel flex flex-col border p-3 lg:sticky lg:top-3 lg:h-[calc(100vh-1.5rem)] lg:shrink-0 lg:overflow-y-auto",
        isSlim ? "lg:w-16" : "lg:w-56",
      )}
    >
      <div
        className={classNames(
          "flex items-center justify-between",
          isSlim && "lg:justify-center",
        )}
      >
        <Logo
          caption={
            user.portal === "customer" ? "Customer portal" : "Operations"
          }
          isMarkOnly={isSlim}
        />
        <button
          type="button"
          aria-expanded={isOpen}
          aria-label="Menu"
          onClick={() => setIsOpen(!isOpen)}
          className="rounded-control grid size-11 place-items-center lg:hidden"
        >
          <MenuIcon aria-hidden />
        </button>
      </div>
      <nav
        aria-label="Main"
        className={classNames(
          "mt-4 flex-col gap-4 lg:flex",
          isSlim && "lg:gap-2",
          isOpen ? "flex" : "hidden",
        )}
      >
        {navigationFor(user).map((group, index) => (
          <div
            key={group.label ?? "start"}
            className={classNames(
              "flex flex-col gap-0.5",
              isSlim && index > 0 && "lg:border-line lg:border-t lg:pt-2",
            )}
          >
            {group.label && (
              <span
                className={classNames(
                  "text-ink-muted px-2.5 pb-1 text-xs font-medium",
                  isSlim && "lg:sr-only",
                )}
              >
                {group.label}
              </span>
            )}
            {group.items.map((item) => (
              <Fragment key={item.href}>
                <SidebarLink
                  item={item}
                  isCurrent={isCurrent(item.href)}
                  isSlim={isSlim}
                  onOpen={close}
                />
                {item.href === "/operations/tickets" && (
                  <div
                    className={classNames(
                      "flex flex-col",
                      isSlim && "lg:hidden",
                    )}
                  >
                    <PinnedViews onOpen={close} />
                  </div>
                )}
              </Fragment>
            ))}
          </div>
        ))}
      </nav>
      <button
        type="button"
        aria-label={isSlim ? "Show menu names" : "Show icons only"}
        title={isSlim ? "Show menu names" : "Show icons only"}
        onClick={toggleSlim}
        className={classNames(
          "text-ink-muted hover:bg-well hover:text-ink mt-auto hidden size-9 shrink-0 place-items-center rounded-[10px] lg:grid",
          isSlim && "self-center",
        )}
      >
        <FoldIcon size={18} aria-hidden />
      </button>
    </aside>
  );
}
