import Link from "next/link";

import { classNames } from "@/lib/class-names";

import type { NavigationItem } from "./navigation";

interface SidebarLinkProps {
  item: NavigationItem;
  isCurrent: boolean;
  /** Shows only the icon on wide screens. The name stays for screen readers. */
  isSlim: boolean;
  onOpen: () => void;
}

/** One entry of the menu. */
export function SidebarLink({
  item,
  isCurrent,
  isSlim,
  onOpen,
}: SidebarLinkProps) {
  return (
    <Link
      href={item.href}
      title={isSlim ? item.label : undefined}
      aria-current={isCurrent ? "page" : undefined}
      onClick={onOpen}
      className={classNames(
        "text-ink-soft hover:bg-well aria-[current=page]:bg-brand-soft aria-[current=page]:text-brand-dark flex min-h-11 items-center gap-3 rounded-[10px] px-2.5 font-medium aria-[current=page]:font-semibold lg:min-h-9",
        isSlim && "lg:justify-center",
      )}
    >
      <item.icon size={18} className="shrink-0" aria-hidden />
      <span className={classNames(isSlim && "lg:sr-only")}>{item.label}</span>
    </Link>
  );
}
