"use client";

import {
  useEffect,
  useId,
  useRef,
  type KeyboardEvent,
  type ReactNode,
} from "react";

import { classNames } from "@/lib/class-names";

/** One tab in a row of them. */
export interface Tab {
  key: string;
  label: ReactNode;
}

interface TabsProps {
  /** Says what the tabs choose between, for screen readers. */
  label: string;
  tabs: readonly Tab[];
  /** Key of the open tab. */
  value: string;
  onChange: (key: string) => void;
  /**
   * `line` underlines the open part of a page. `pill` fills it, for a row of
   * saved choices above a list.
   */
  look?: "line" | "pill";
  /** Id of the part the tabs show, so screen readers can go to it. */
  panelId?: string;
  className?: string;
}

/** The row scrolls sideways when the tabs do not fit. */
const ROW_LOOK = "flex overflow-x-auto [scrollbar-width:thin]";

/** The focus ring goes inside, as the scrolling row would cut it off. */
const TAB_LOOK =
  "inline-flex shrink-0 items-center gap-1.5 whitespace-nowrap transition-colors focus-visible:-outline-offset-3";

const LOOKS = {
  line: {
    // The line is a shadow, so the open tab can cover it inside a scrolling row.
    row: "gap-x-1 shadow-[inset_0_-1px_0_var(--color-line)]",
    tab: "text-ink-soft hover:text-ink aria-selected:border-brand aria-selected:text-brand-dark min-h-10 border-b-2 border-transparent px-3 font-medium aria-selected:font-semibold",
  },
  pill: {
    row: "gap-1.5",
    tab: "rounded-control text-ink-soft hover:bg-panel aria-selected:bg-brand-soft aria-selected:text-brand-dark min-h-10 px-3.5 font-medium",
  },
};

/**
 * A row of tabs that shows which choice is open and switches with one click.
 * Takes the place of a drop-down list wherever it picks what the page shows.
 *
 * Works with the keyboard as screen readers expect: Tab goes to the open tab,
 * the arrows, Home and End move between tabs and open them. When the tabs do
 * not fit, as on a phone, the row scrolls sideways and keeps the open tab in
 * view.
 */
export function Tabs({
  label,
  tabs,
  value,
  onChange,
  look = "line",
  panelId,
  className,
}: TabsProps) {
  const rowId = useId();
  const row = useRef<HTMLDivElement>(null);
  const tabId = (key: string) => `${rowId}-${key}`;

  // Scrolls the row, and never the page, as little as needed to show the
  // open tab.
  useEffect(() => {
    const box = row.current;
    const tab = box?.querySelector("[aria-selected=true]");
    if (!box || !tab) return;
    const outer = box.getBoundingClientRect();
    const inner = tab.getBoundingClientRect();
    if (inner.left < outer.left) box.scrollLeft -= outer.left - inner.left;
    else if (inner.right > outer.right)
      box.scrollLeft += inner.right - outer.right;
  }, [value]);

  function pressKey(event: KeyboardEvent) {
    const index = tabs.findIndex((tab) => tab.key === value);
    const moves: Record<string, number> = {
      ArrowRight: index + 1,
      ArrowLeft: index - 1,
      Home: 0,
      End: tabs.length - 1,
    };
    const to = moves[event.key];
    if (to === undefined) return;
    event.preventDefault();
    // The arrows go round, as in most tab rows.
    const next = tabs[(to + tabs.length) % tabs.length];
    if (!next) return;
    if (next.key !== value) onChange(next.key);
    document.getElementById(tabId(next.key))?.focus();
  }

  return (
    <div
      ref={row}
      role="tablist"
      aria-label={label}
      onKeyDown={pressKey}
      className={classNames(ROW_LOOK, LOOKS[look].row, className)}
    >
      {tabs.map((tab, index) => {
        const isOpen = tab.key === value;
        // Without an open tab, the first one takes the keyboard.
        const takesFocus =
          isOpen || (index === 0 && !tabs.some(({ key }) => key === value));
        return (
          <button
            key={tab.key}
            id={tabId(tab.key)}
            type="button"
            role="tab"
            aria-selected={isOpen}
            aria-controls={isOpen ? panelId : undefined}
            tabIndex={takesFocus ? 0 : -1}
            onClick={() => !isOpen && onChange(tab.key)}
            className={classNames(TAB_LOOK, LOOKS[look].tab)}
          >
            {tab.label}
          </button>
        );
      })}
    </div>
  );
}
