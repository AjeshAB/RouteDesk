import Link from "next/link";

import { Logo } from "@/components/layout/logo";
import { ThemeSwitch } from "@/features/theme/theme-switch";

import { SiteMenu } from "./site-menu";
import { MENU_LINKS } from "./site-links";

/** The bar that floats at the top of every page of the public website. */
export function SiteHeader() {
  return (
    <header className="sticky top-3.5 z-20 px-4 pt-3.5">
      <div className="border-line bg-panel/85 mx-auto flex max-w-[70rem] items-center justify-between gap-3 rounded-full border py-2 pr-2 pl-4 shadow-[0_10px_30px_-18px_rgb(0_0_0/0.35)] backdrop-blur-md">
        <Link href="/" aria-label="RouteDesk, home">
          <Logo />
        </Link>
        <nav aria-label="Main" className="hidden gap-0.5 lg:flex">
          {MENU_LINKS.map((link) => (
            <Link
              key={link.href}
              href={link.href}
              className="text-ink-soft hover:bg-well hover:text-ink rounded-full px-3.5 py-2.5 font-medium"
            >
              {link.label}
            </Link>
          ))}
        </nav>
        <div className="flex items-center gap-2">
          <span className="hidden sm:block">
            <ThemeSwitch />
          </span>
          <Link
            href="/login"
            className="border-line bg-panel text-ink hover:bg-well hidden rounded-full border px-5 py-2.5 font-semibold md:block"
          >
            Log in
          </Link>
          <Link
            href="/contact"
            className="bg-brand text-on-brand hover:bg-brand-dark rounded-full px-5 py-2.5 font-semibold"
          >
            Talk to us
          </Link>
          <SiteMenu />
        </div>
      </div>
    </header>
  );
}
