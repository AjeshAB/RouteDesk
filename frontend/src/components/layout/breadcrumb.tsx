"use client";

import { ChevronDown } from "lucide-react";
import Link from "next/link";

import { Menu } from "@/components/ui/menu";

import type { Place } from "./find-place";

interface BreadcrumbProps {
  place: Place;
  /** Opens the pages of the area from its name, while the second bar is hidden. */
  hasMenu: boolean;
}

/** The area and the page you are in, or whose record you look at. */
export function Breadcrumb({ place, hasMenu }: BreadcrumbProps) {
  const { area, item } = place;
  return (
    <nav
      aria-label="You are here"
      className="hidden shrink-0 items-center gap-2 px-1 md:flex"
    >
      {area.label !== item.label && (
        <>
          {hasMenu ? (
            <Menu
              items={area.items.map(({ label, href, icon }) => ({
                label,
                href,
                icon,
              }))}
              className="text-ink-soft hover:bg-well -mx-1 inline-flex min-h-9 items-center gap-1 rounded-[10px] px-2"
            >
              {area.label}
              <ChevronDown size={14} aria-hidden />
            </Menu>
          ) : (
            <span className="text-ink-muted">{area.label}</span>
          )}
          <span aria-hidden className="text-ink-muted">
            /
          </span>
        </>
      )}
      <Link
        href={item.href}
        className="font-semibold underline-offset-4 hover:underline"
      >
        {item.label}
      </Link>
    </nav>
  );
}
