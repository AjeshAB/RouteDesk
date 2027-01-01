"use client";

import { useId, type ReactNode } from "react";

import { replaceAddressQuery, useAddressQuery } from "@/lib/use-address-query";

import { Tabs } from "./tabs";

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
 * Splits a long page into parts and shows one at a time, as tabs. On a phone
 * the tabs scroll sideways.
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
  const panelId = useId();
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

  if (shown.length === 1) return current.content;
  return (
    <>
      <Tabs
        label={label}
        tabs={shown}
        value={current.key}
        onChange={open}
        panelId={panelId}
      />
      {/*
       * A new key fades the part in when another tab opens. The gap comes
       * from the page, so the part is spaced as if it stood there itself.
       */}
      <div
        key={current.key}
        id={panelId}
        role="tabpanel"
        aria-label={current.label}
        className="fade-in flex min-w-0 flex-col gap-[inherit]"
      >
        {current.content}
      </div>
    </>
  );
}
