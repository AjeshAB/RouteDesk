import Link from "next/link";

import { classNames } from "@/lib/class-names";

import { Logo } from "./logo";
import type { NavigationArea } from "./navigation";

interface AreaBarProps {
  areas: NavigationArea[];
  current: NavigationArea | undefined;
}

/** The first bar of the menu: an icon for each area, with its name beside it. */
export function AreaBar({ areas, current }: AreaBarProps) {
  return (
    <nav
      aria-label="Areas"
      className="sticky top-3 z-10 hidden h-[calc(100vh-1.5rem)] w-12 shrink-0 flex-col items-center gap-2 pt-1 lg:flex"
    >
      <Link href={areas[0]?.items[0]?.href ?? "/"} className="mb-3">
        <Logo isMarkOnly />
      </Link>
      {areas.map((area) => (
        <AreaLink
          key={area.label}
          area={area}
          isCurrent={area.label === current?.label}
        />
      ))}
    </nav>
  );
}

function AreaLink({
  area,
  isCurrent,
}: {
  area: NavigationArea;
  isCurrent: boolean;
}) {
  return (
    <>
      {area.isApart && <span aria-hidden className="bg-line my-1 h-px w-6" />}
      <Link
        href={area.items[0]?.href ?? "/"}
        aria-current={isCurrent ? "true" : undefined}
        className={classNames(
          "group relative grid size-11 place-items-center rounded-xl border",
          isCurrent
            ? "border-brand bg-brand-soft text-brand-dark"
            : "text-ink-soft hover:bg-panel hover:border-line border-transparent",
        )}
      >
        <area.icon size={20} aria-hidden />
        <span className="bg-ink text-ground pointer-events-none absolute left-full z-20 ml-2 rounded-lg px-2.5 py-1 text-sm font-medium whitespace-nowrap opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100">
          {area.label}
        </span>
      </Link>
    </>
  );
}
