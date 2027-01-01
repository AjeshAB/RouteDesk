import Link from "next/link";
import { Fragment } from "react";

import { PinnedViews } from "@/features/ticket-views/pinned-views";

import type { NavigationArea, NavigationItem } from "./navigation";

interface PageLinksProps {
  area: NavigationArea;
  current: NavigationItem | undefined;
  /** Runs when one is opened, for example to close the menu. */
  onOpen?: () => void;
}

/** The pages of an area, below each other. */
export function PageLinks({ area, current, onOpen }: PageLinksProps) {
  return (
    <ul className="flex flex-col gap-0.5">
      {area.items.map((item, index) => (
        <Fragment key={item.href}>
          {item.group && item.group !== area.items[index - 1]?.group && (
            <li className="text-ink-muted px-2.5 pt-2 pb-1 text-xs font-medium">
              {item.group}
            </li>
          )}
          <li>
            <Link
              href={item.href}
              aria-current={item.href === current?.href ? "page" : undefined}
              onClick={onOpen}
              className="text-ink-soft hover:bg-well aria-[current=page]:bg-brand-soft aria-[current=page]:text-brand-dark flex min-h-11 items-center gap-3 rounded-[10px] px-2.5 font-medium aria-[current=page]:font-semibold lg:min-h-9"
            >
              <item.icon size={18} className="shrink-0" aria-hidden />
              {item.label}
            </Link>
          </li>
        </Fragment>
      ))}
      {area.items.some(({ href }) => href === "/operations/tickets") && (
        <PinnedViews onOpen={onOpen} />
      )}
    </ul>
  );
}
