"use client";

import { Check, type LucideIcon } from "lucide-react";
import Link from "next/link";
import type { KeyboardEvent, ReactNode } from "react";

import { classNames } from "@/lib/class-names";

import { POPUP_LOOK, POPUP_ROW_LOOK } from "./popup-look";
import { usePopup } from "./use-popup";

/** One thing to do or to open. Give it either `href` or `onSelect`. */
export interface MenuItem {
  label: string;
  icon?: LucideIcon;
  href?: string;
  onSelect?: () => void;
  /** For a few entries of which one is chosen. */
  isChosen?: boolean;
  /** Red, for what removes something. */
  isDanger?: boolean;
  /** Draws a line above it. */
  startsGroup?: boolean;
}

interface MenuProps {
  /** Names the button for screen readers, if its content does not. */
  label?: string;
  /** What is on the button. */
  children: ReactNode;
  items: MenuItem[];
  /** Shown above the entries. */
  header?: ReactNode;
  align?: "start" | "end";
  isDisabled?: boolean;
  /** Look of the button. */
  className: string;
}

/** A button that opens a list of things to do. */
export function Menu({
  label,
  children,
  items,
  header,
  align,
  isDisabled,
  className,
}: MenuProps) {
  const { isOpen, close, triggerProps, popupProps } = usePopup({
    align,
    onOpened: (popup) => rowsOf(popup)[0]?.focus(),
  });

  function pressKey(event: KeyboardEvent<HTMLElement>) {
    if (event.key === "Tab") return close();
    const rows = rowsOf(event.currentTarget);
    const current = rows.findIndex((row) => row === document.activeElement);
    const next = {
      ArrowDown: (current + 1) % rows.length,
      ArrowUp: (current - 1 + rows.length) % rows.length,
      Home: 0,
      End: rows.length - 1,
    }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    rows[next]?.focus();
  }

  return (
    <>
      <button
        type="button"
        aria-haspopup="menu"
        aria-label={label}
        title={label}
        disabled={isDisabled}
        {...triggerProps}
        className={className}
      >
        {children}
      </button>
      <div
        role="menu"
        aria-label={label}
        {...popupProps}
        onKeyDown={pressKey}
        className={POPUP_LOOK}
      >
        {isOpen && header}
        {isOpen &&
          items.map((item) => (
            <MenuRow key={item.label} item={item} onChosen={close} />
          ))}
      </div>
    </>
  );
}

function MenuRow({ item, onChosen }: { item: MenuItem; onChosen: () => void }) {
  const { label, icon: Icon, href, onSelect, isChosen } = item;
  const shared = {
    role: isChosen === undefined ? "menuitem" : "menuitemradio",
    "aria-checked": isChosen,
    tabIndex: -1,
    className: classNames(
      POPUP_ROW_LOOK,
      "hover:bg-well focus:bg-well font-medium whitespace-nowrap",
      item.isDanger && "text-bad",
    ),
  };
  const content = (
    <>
      {Icon && <Icon size={17} aria-hidden className="shrink-0" />}
      <span className="flex-1">{label}</span>
      {isChosen && <Check size={16} aria-hidden className="text-brand" />}
    </>
  );
  return (
    <>
      {item.startsGroup && (
        <div role="separator" className="border-line my-1.5 border-t" />
      )}
      {href ? (
        <Link href={href} onClick={onChosen} {...shared}>
          {content}
        </Link>
      ) : (
        <button
          type="button"
          onClick={() => {
            // First, so that a dialog can take the focus afterwards.
            onChosen();
            onSelect?.();
          }}
          {...shared}
        >
          {content}
        </button>
      )}
    </>
  );
}

/** The entries of an open menu, in order. */
function rowsOf(menu: HTMLElement): HTMLElement[] {
  return [...menu.querySelectorAll<HTMLElement>("[role^=menuitem]")];
}
