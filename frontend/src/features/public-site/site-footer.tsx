import Link from "next/link";

import { Logo } from "@/components/layout/logo";

import type { SiteDetails } from "./site-details";
import { POLICY_LINKS, SOURCE_CODE_URL, type SiteLink } from "./site-links";

const PRODUCT_LINKS: SiteLink[] = [
  { label: "Features", href: "/#features" },
  { label: "Insights", href: "/#insights" },
  { label: "Live demo", href: "/demo" },
  { label: "Log in", href: "/login" },
];

/** The bottom of every page of the public website. */
export function SiteFooter({ details }: { details: SiteDetails }) {
  const year = new Date().getFullYear();
  return (
    <footer className="border-line bg-panel border-t">
      <div className="mx-auto flex max-w-[70rem] flex-wrap justify-between gap-8 px-6 pt-12 pb-7 text-sm">
        <div className="text-ink-muted flex flex-[1_1_16rem] flex-col gap-2.5">
          <Logo />
          <span>Managed internet service portal.</span>
          <span>
            © {year} {details.companyName} · {details.address}
          </span>
        </div>
        <LinkColumn title="Product" links={PRODUCT_LINKS} />
        <LinkColumn
          title="Company"
          links={[
            { label: "Contact", href: "/contact" },
            { label: "Source code", href: SOURCE_CODE_URL },
          ]}
        />
        <LinkColumn title="Policies" links={POLICY_LINKS} />
      </div>
    </footer>
  );
}

function LinkColumn({ title, links }: { title: string; links: SiteLink[] }) {
  return (
    <nav aria-label={title} className="flex flex-col gap-2">
      <strong>{title}</strong>
      {links.map((link) => (
        <Link
          key={link.href}
          href={link.href}
          className="text-ink-soft hover:text-ink underline-offset-4 hover:underline"
        >
          {link.label}
        </Link>
      ))}
    </nav>
  );
}
