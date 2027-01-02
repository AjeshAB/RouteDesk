import Link from "next/link";

import { classNames } from "@/lib/class-names";

import type { Policy } from "./policies/policy";
import type { SiteDetails } from "./site-details";
import { POLICY_LINKS } from "./site-links";

interface PolicyPageProps {
  policy: Policy;
  /** The address of this policy, to mark it in the tabs. */
  href: string;
  details: SiteDetails;
}

/** One of the three policies, with tabs to the others. */
export function PolicyPage({ policy, href, details }: PolicyPageProps) {
  return (
    <div className="mx-auto flex max-w-[70rem] flex-col gap-6 px-6 pt-12 pb-[72px]">
      <div className="flex flex-col gap-1.5">
        <h1 className="text-[40px] leading-[1.1] font-semibold tracking-[-0.02em]">
          {policy.title}
        </h1>
        <span className="text-ink-muted">{details.companyName}</span>
      </div>
      <nav
        aria-label="Policies"
        className="bg-well flex flex-wrap gap-1 self-start rounded-[14px] p-1"
      >
        {POLICY_LINKS.map((link) => (
          <Link
            key={link.href}
            href={link.href}
            aria-current={link.href === href ? "page" : undefined}
            className={classNames(
              "rounded-[10px] px-4 py-2.5 font-semibold",
              link.href === href
                ? "bg-panel text-brand-dark shadow-sm"
                : "text-ink-muted hover:text-ink",
            )}
          >
            {link.label}
          </Link>
        ))}
      </nav>
      <div className="flex flex-wrap items-start gap-6">
        <aside className="border-line bg-panel flex max-w-72 min-w-0 flex-[1_1_14rem] flex-col gap-0.5 rounded-[20px] border p-4">
          <span className="text-ink-muted px-2.5 pt-1 pb-2 text-[13px] font-semibold">
            On this page
          </span>
          {policy.sections.map((section) => (
            <a
              key={section.id}
              href={`#${section.id}`}
              className="text-ink-soft hover:bg-well rounded-[10px] px-2.5 py-2"
            >
              {section.heading}
            </a>
          ))}
        </aside>
        <article className="border-line bg-panel flex max-w-[51rem] min-w-0 flex-[999_1_35rem] flex-col gap-5 rounded-[20px] border p-8 leading-[1.55]">
          <p className="text-ink-soft text-base">{policy.intro}</p>
          {policy.sections.map((section) => (
            <section
              key={section.id}
              id={section.id}
              className="flex scroll-mt-28 flex-col gap-1.5"
            >
              <h2 className="text-[19px] font-semibold">{section.heading}</h2>
              <p className="text-ink-soft">{section.text}</p>
            </section>
          ))}
          <p className="border-line text-ink-muted border-t pt-3.5 text-sm">
            Questions about this page? Write to {details.email} or use the{" "}
            <Link href="/contact" className="text-brand underline">
              contact form
            </Link>
            .
          </p>
        </article>
      </div>
    </div>
  );
}
