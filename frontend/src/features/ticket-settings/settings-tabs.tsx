"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";

const BASE = "/operations/settings/tickets";

const TABS = [
  { href: BASE, label: "Statuses and types" },
  { href: `${BASE}/times`, label: "Time targets" },
  { href: `${BASE}/rules`, label: "Rules" },
  { href: `${BASE}/replies`, label: "Saved replies" },
  { href: `${BASE}/emails`, label: "Emails" },
];

/** Leads to the pages with settings for tickets. */
export function SettingsTabs() {
  const path = usePathname();
  return (
    <nav aria-label="Ticket settings">
      <ul className="border-line bg-panel rounded-control flex w-fit flex-wrap gap-1 border p-1">
        {TABS.map(({ href, label }) => (
          <li key={href}>
            <Link
              href={href}
              aria-current={path === href ? "page" : undefined}
              className="text-ink-soft hover:bg-well aria-[current]:bg-brand-soft aria-[current]:text-brand-dark inline-flex min-h-9 items-center rounded-[10px] px-3 font-medium"
            >
              {label}
            </Link>
          </li>
        ))}
      </ul>
    </nav>
  );
}
