import { Menu as MenuIcon } from "lucide-react";
import Link from "next/link";

import { ThemeSwitch } from "@/features/theme/theme-switch";

import { MENU_LINKS } from "./site-links";

/**
 * The menu on small screens, where the links do not fit in the bar. A plain
 * disclosure, so it works before any script has loaded.
 */
export function SiteMenu() {
  return (
    <details className="group relative lg:hidden">
      <summary
        aria-label="Menu"
        className="border-line text-ink-soft grid size-11 list-none place-items-center rounded-full border [&::-webkit-details-marker]:hidden"
      >
        <MenuIcon size={18} aria-hidden />
      </summary>
      <nav
        aria-label="Main"
        className="border-line bg-panel absolute top-14 right-0 flex w-64 flex-col gap-0.5 rounded-[20px] border p-2 shadow-lg"
      >
        {MENU_LINKS.map((link) => (
          <Link
            key={link.href}
            href={link.href}
            className="text-ink-soft hover:bg-well rounded-control px-3 py-2.5 font-medium"
          >
            {link.label}
          </Link>
        ))}
        <Link
          href="/login"
          className="text-ink-soft hover:bg-well rounded-control px-3 py-2.5 font-medium"
        >
          Log in
        </Link>
        <span className="px-1 pt-2 sm:hidden">
          <ThemeSwitch />
        </span>
      </nav>
    </details>
  );
}
