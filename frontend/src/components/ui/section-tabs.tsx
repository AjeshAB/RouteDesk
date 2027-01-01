"use client";

import type { ReactNode } from "react";

import { replaceAddressQuery, useAddressQuery } from "@/lib/use-address-query";

import { Select } from "./select";

/** One part of a page. */
export interface Section {
  /** Its name in the address. Never change one, or saved links break. */
  key: string;
  label: string;
  /** Leaves it out, for people who may not see what is in it. */
  isHidden?: boolean;
  content: ReactNode;
}

interface SectionTabsProps {
  /** Says what the parts belong to, for screen readers. */
  label: string;
  sections: Section[];
  /** Name in the address. Only needed if a page has two of these. */
  param?: string;
}

/**
 * Splits a long page into parts and shows one at a time. On a phone, a
 * drop-down list takes the place of the tabs.
 *
 * The open part is in the address, so "back" and links to colleagues lead to
 * it. Only that part is drawn, and so only its data is loaded.
 */
export function SectionTabs({
  label,
  sections,
  param = "tab",
}: SectionTabsProps) {
  const query = useAddressQuery();
  const shown = sections.filter((section) => !section.isHidden);
  const current =
    shown.find((section) => section.key === query.get(param)) ?? shown[0];
  if (!current) return null;

  function open(key: string) {
    const next = new URLSearchParams(query);
    if (key === shown[0]?.key) next.delete(param);
    else next.set(param, key);
    replaceAddressQuery(next);
  }

  return (
    <>
      {shown.length > 1 && (
        <>
          <Select
            aria-label={label}
            className="sm:hidden"
            options={shown.map(({ key, label }) => ({ value: key, label }))}
            value={current.key}
            onChange={open}
          />
          <nav
            aria-label={label}
            className="border-line hidden flex-wrap gap-x-1 border-b sm:flex"
          >
            {shown.map((section) => (
              <button
                key={section.key}
                type="button"
                aria-current={section === current ? "true" : undefined}
                onClick={() => open(section.key)}
                className="text-ink-soft hover:text-ink aria-[current]:border-brand aria-[current]:text-brand-dark -mb-px min-h-10 border-b-2 border-transparent px-3 font-medium aria-[current]:font-semibold"
              >
                {section.label}
              </button>
            ))}
          </nav>
        </>
      )}
      {current.content}
    </>
  );
}
