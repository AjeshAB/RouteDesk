"use client";

import { ArrowLeft, X } from "lucide-react";
import { useRouter } from "next/navigation";
import { useId, useState, type KeyboardEvent } from "react";

import { navigationFor } from "@/components/layout/navigation";
import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { TextInput } from "@/components/ui/text-input";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import type { SearchKind } from "@/lib/api/generated";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { searchSections, type SearchEntry } from "./search-entries";
import { SEARCH_KINDS } from "./search-kinds";
import { SearchResults } from "./search-results";
import { MIN_SEARCH_LENGTH, useSearch } from "./use-search";

/** Searches everything that the person can open. */
export function SearchDialog({ onClose }: { onClose: () => void }) {
  const user = useCurrentUser();
  const router = useRouter();
  const listId = useId();
  const [typed, setTyped] = useState("");
  const [kind, setKind] = useState<SearchKind | null>(null);
  const [chosenKey, setChosenKey] = useState<string>();

  const text = typed.trim();
  const settled = useDebouncedValue(text, 200);
  const isLongEnough =
    text.length >= MIN_SEARCH_LENGTH && settled.length >= MIN_SEARCH_LENGTH;
  const { data, error, isPlaceholderData } = useSearch(settled, kind);
  const sections =
    isLongEnough && data
      ? searchSections(user.portal, navigationFor(user), settled, data, kind)
      : [];
  const entries = sections.flatMap((section) => section.entries);
  const active = entries.find((entry) => entry.key === chosenKey) ?? entries[0];
  const isCurrent = text === settled && !isPlaceholderData;
  const shown = kind && data?.find((group) => group.kind === kind);

  const showKind = (next: SearchKind | null) => {
    setKind(next);
    setChosenKey(undefined);
    document.getElementById(`${listId}-input`)?.focus();
  };

  const open = (entry: SearchEntry) => {
    if (entry.type === "more") return showKind(entry.kind);
    onClose();
    router.push(entry.href);
  };

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      // The browser would only empty the box at first.
      event.preventDefault();
      return onClose();
    }
    // Enter and arrows also choose among suggestions of Indian keyboards.
    if (event.nativeEvent.isComposing || !active) return;
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step) {
      event.preventDefault();
      const next = entries.indexOf(active) + step;
      setChosenKey(entries.at(next % entries.length)?.key);
    } else if (event.key === "Enter") {
      event.preventDefault();
      // What is on screen may still belong to what was typed before.
      if (isCurrent) open(active);
    }
  };

  return (
    <Dialog title="Search" placement="top" onClose={onClose}>
      <div className="flex gap-2">
        <TextInput
          id={`${listId}-input`}
          type="search"
          role="combobox"
          autoFocus
          autoComplete="off"
          maxLength={200}
          aria-label="Search everything"
          aria-expanded={entries.length > 0}
          aria-controls={listId}
          aria-activedescendant={active && `${listId}-${active.key}`}
          placeholder="Name, code, phone number, IP address…"
          value={typed}
          onChange={(event) => {
            setTyped(event.target.value);
            setChosenKey(undefined);
          }}
          onKeyDown={onKeyDown}
        />
        {/* Phones have no Escape key. */}
        <Button icon={X} onClick={onClose}>
          Close
        </Button>
      </div>
      {kind && (
        <div className="mt-3 flex flex-wrap items-center gap-x-3 gap-y-1">
          <Button icon={ArrowLeft} look="quiet" onClick={() => showKind(null)}>
            Search everything
          </Button>
          <span className="text-ink-muted text-sm">
            {shown && shown.total > shown.hits.length
              ? `The best ${shown.hits.length} of ${shown.total}. Add a word to narrow them down.`
              : `Only ${SEARCH_KINDS[kind].label.toLowerCase()}`}
          </span>
        </div>
      )}
      <div className="mt-3 max-h-[60vh] overflow-y-auto">
        {!isLongEnough && (
          <p className="text-ink-muted px-3 py-2">
            Type at least 2 characters. Use several words to narrow it down,
            such as an ISP and a city.
          </p>
        )}
        {isLongEnough && <ErrorAlert error={error} />}
        {isLongEnough && !data && !error && <Loading />}
        {isLongEnough && data && isCurrent && entries.length === 0 && (
          <p role="status" className="text-ink-muted px-3 py-2">
            Nothing found for “{settled}”. Check the spelling or try fewer
            words.
          </p>
        )}
        <SearchResults
          id={listId}
          sections={sections}
          search={settled}
          activeKey={active?.key}
          onActivate={setChosenKey}
          onOpen={onClose}
          onShowKind={showKind}
        />
      </div>
    </Dialog>
  );
}
