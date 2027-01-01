"use client";

import { Check, ChevronDown } from "lucide-react";
import { useId, useRef, useState, type KeyboardEvent } from "react";

import { classNames } from "@/lib/class-names";

import { matchOptions, nextByLetter } from "./match-options";
import { POPUP_LOOK, POPUP_ROW_LOOK } from "./popup-look";
import type { SelectOption } from "./select-option";
import { CONTROL_LOOK, TextInput } from "./text-input";
import { usePopup } from "./use-popup";

/** Lists longer than this get a search box. */
const LONG_LIST = 8;

interface SelectProps {
  id?: string;
  /** Names the list for screen readers. Leave out inside a `Field`. */
  "aria-label"?: string;
  "aria-invalid"?: boolean;
  "aria-describedby"?: string;
  options: SelectOption[];
  /** Text of an empty first entry. Leave out if a choice is always made. */
  emptyLabel?: string;
  /** Stops a form from being sent while nothing is chosen. */
  required?: boolean;
  disabled?: boolean;
  value: string;
  onChange: (value: string) => void;
  /** Mostly for its width. */
  className?: string;
}

/**
 * A drop-down list in the look of RouteDesk. Long ones can be searched.
 *
 * Works with the keyboard like the browser's own: arrows, Home, End, Enter,
 * Escape, and letters to jump to an entry.
 */
export function Select({
  options,
  emptyLabel,
  required = false,
  disabled = false,
  value,
  onChange,
  className,
  ...control
}: SelectProps) {
  const listId = useId();
  const all =
    emptyLabel === undefined
      ? options
      : [{ value: "", label: emptyLabel }, ...options];
  const hasSearch = all.length > LONG_LIST;
  const [search, setSearch] = useState("");
  const [active, setActive] = useState(0);
  const button = useRef<HTMLSpanElement>(null);
  const { isOpen, open, close, triggerProps, popupProps } = usePopup({
    onOpened: (popup) => {
      popup.querySelector("input")?.focus();
      showRow(popup.querySelector("[aria-selected=true]"));
    },
  });
  const shown = hasSearch ? matchOptions(all, search) : all;
  const chosen = all.find((option) => option.value === value);
  const optionId = (index: number) => `${listId}-${index}`;

  function goTo(index: number) {
    const next = Math.min(Math.max(index, 0), shown.length - 1);
    setActive(next);
    showRow(document.getElementById(optionId(next)));
  }

  function choose(option: SelectOption | undefined) {
    if (!option) return;
    close();
    if (option.value !== value) onChange(option.value);
  }

  function pressKey(event: KeyboardEvent) {
    const isTyping = event.target instanceof HTMLInputElement;
    const moves: Record<string, () => void> = {
      ArrowDown: () => goTo(active + 1),
      ArrowUp: () => goTo(active - 1),
      PageDown: () => goTo(active + 8),
      PageUp: () => goTo(active - 8),
      Enter: () => choose(shown[active]),
      // In the search box, these belong to the text.
      ...(!isTyping && {
        Home: () => goTo(0),
        End: () => goTo(shown.length - 1),
        " ": () => choose(shown[active]),
      }),
    };
    if (event.key === "Tab") return close();
    const move = moves[event.key];
    if (move) {
      event.preventDefault();
      if (isOpen) move();
      else if (!["Home", "End"].includes(event.key)) open();
    } else if (
      !isTyping &&
      event.key.length === 1 &&
      !event.ctrlKey &&
      !event.metaKey &&
      !event.altKey
    ) {
      open();
      goTo(nextByLetter(shown, event.key, active));
    }
  }

  const activeId = isOpen && shown.length > 0 ? optionId(active) : undefined;
  return (
    <div className={classNames("relative w-full min-w-0", className)}>
      <button
        type="button"
        role="combobox"
        aria-haspopup="listbox"
        aria-required={required || undefined}
        disabled={disabled}
        {...control}
        {...triggerProps}
        aria-expanded={isOpen}
        aria-controls={listId}
        aria-activedescendant={activeId}
        onKeyDown={pressKey}
        // Browsers press a button when the space bar is let go.
        onKeyUp={(event) => event.key === " " && event.preventDefault()}
        className={classNames(
          CONTROL_LOOK,
          "flex items-center justify-between gap-2 text-left disabled:cursor-not-allowed",
        )}
      >
        <span
          ref={button}
          className={classNames("truncate", !chosen?.value && "text-ink-soft")}
        >
          {chosen?.label || "\u00a0"}
        </span>
        <ChevronDown
          size={16}
          aria-hidden
          className={classNames(
            "text-ink-muted shrink-0 transition-transform",
            isOpen && "rotate-180",
          )}
        />
      </button>
      {required && (
        // Lets the browser ask for a choice before the form is sent.
        <input
          tabIndex={-1}
          aria-hidden
          required
          value={value}
          onChange={() => {}}
          onFocus={() => button.current?.parentElement?.focus()}
          className="pointer-events-none absolute inset-x-0 bottom-0 h-px opacity-0"
        />
      )}
      <div
        {...popupProps}
        onBeforeToggle={(event) => {
          popupProps.onBeforeToggle(event);
          if (event.newState === "closed") return;
          setSearch("");
          setActive(
            Math.max(
              0,
              all.findIndex((option) => option.value === value),
            ),
          );
        }}
        onKeyDown={pressKey}
        className={POPUP_LOOK}
      >
        {isOpen && hasSearch && (
          <div className="bg-panel sticky -top-1.5 z-10 -mx-1.5 -mt-1.5 mb-1 p-1.5">
            <TextInput
              role="combobox"
              aria-label="Search this list"
              aria-expanded
              aria-controls={listId}
              aria-activedescendant={activeId}
              autoComplete="off"
              placeholder="Search"
              value={search}
              onChange={(event) => {
                setSearch(event.target.value);
                setActive(0);
              }}
            />
          </div>
        )}
        {isOpen && shown.length === 0 && (
          <p className="text-ink-muted px-2.5 py-2">Nothing matches.</p>
        )}
        {isOpen && (
          <div
            role="listbox"
            id={listId}
            aria-label={control["aria-label"] ?? "Choices"}
          >
            {shown.map((option, index) => (
              <div key={option.value}>
                {option.group && option.group !== shown[index - 1]?.group && (
                  <div
                    aria-hidden
                    className="text-ink-muted px-2.5 pt-2 pb-1 text-xs font-medium"
                  >
                    {option.group}
                  </div>
                )}
                <div
                  role="option"
                  id={optionId(index)}
                  aria-selected={option.value === value}
                  data-active={index === active || undefined}
                  // Keeps the focus where the keyboard is listened to.
                  onPointerDown={(event) => event.preventDefault()}
                  onPointerMove={() => index !== active && setActive(index)}
                  onClick={() => choose(option)}
                  className={classNames(
                    POPUP_ROW_LOOK,
                    "data-active:bg-well aria-selected:bg-brand-soft aria-selected:text-brand-dark data-active:aria-selected:ring-brand cursor-pointer justify-between aria-selected:font-semibold data-active:aria-selected:ring-1",
                  )}
                >
                  {option.label}
                  {option.value === value && (
                    <Check size={16} aria-hidden className="shrink-0" />
                  )}
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

/** Scrolls a list as little as needed to show one of its rows. */
function showRow(row: Element | null) {
  row?.scrollIntoView({ block: "nearest" });
}
