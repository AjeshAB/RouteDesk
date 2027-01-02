"use client";

import { Sparkles, Trash2, X } from "lucide-react";
import { useRouter } from "next/navigation";
import { useId, useState, type KeyboardEvent } from "react";

import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";
import { ErrorAlert } from "@/components/ui/error-alert";
import type { SearchKind } from "@/lib/api/generated";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { QueryReading } from "./query-reading";
import { readQuery } from "./read-query";
import { loadRecent, saveRecent, withRecent } from "./recent-searches";
import { SearchChips } from "./search-chips";
import { startSections, type SearchEntry } from "./search-entries";
import { SearchFooter } from "./search-footer";
import { SEARCH_KINDS } from "./search-kinds";
import { SearchResults } from "./search-results";
import { SearchThinking } from "./search-thinking";
import { useSearchAnswer } from "./use-search-answer";

/** Phrases to start from, with made-up names. */
const EXAMPLES = [
  "down links in Kochi",
  "open tickets Jio",
  "planned locations in Pune",
  "live Airtel links",
];

/**
 * Searches everything that the person can open, as a box that reads plain
 * phrases such as "down links in Mysuru". Chips narrow it to one kind, and
 * recent searches and examples help before anything is typed.
 */
export function SearchDialog({ onClose }: { onClose: () => void }) {
  const router = useRouter();
  const listId = useId();
  const inputId = `${listId}-input`;
  const [typed, setTyped] = useState("");
  const [chosen, setChosen] = useState<SearchKind | null>(null);
  const [chosenKey, setChosenKey] = useState<string>();
  // The dialog only opens in the browser, where storage can be read.
  const [recent, setRecent] = useState(loadRecent);

  const clean = typed.trim();
  const settled = useDebouncedValue(clean, 200);
  const read = readQuery(settled, chosen);
  const answer = useSearchAnswer(read, settled);
  const isStart = clean === "";
  const sections = isStart ? startSections(recent, EXAMPLES) : answer.sections;
  const entries = sections.flatMap((section) => section.entries);
  const active = entries.find((entry) => entry.key === chosenKey) ?? entries[0];
  const isCurrent = clean === settled && answer.isSettled;
  const isBusy = !isStart && (clean !== settled || answer.isBusy);

  const focusBox = () => document.getElementById(inputId)?.focus();

  const setText = (text: string) => {
    setTyped(text);
    setChosenKey(undefined);
  };

  /** Puts a recent search or an example in the box, as if it was typed. */
  const ask = (text: string) => {
    setChosen(null);
    setText(text);
    focusBox();
  };

  /** A chip replaces the kind and state that were read from the words. */
  const choose = (kind: SearchKind | null) => {
    const current = readQuery(clean, chosen);
    if (current.isPhrase && chosen === null) setText(current.text);
    setChosen(kind);
    setChosenKey(undefined);
    focusBox();
  };

  const remember = () => {
    const next = withRecent(recent, clean);
    setRecent(next);
    saveRecent(next);
  };

  const open = (entry: SearchEntry) => {
    if (entry.type === "more") return choose(entry.kind);
    if (entry.type === "ask") return ask(entry.text);
    remember();
    onClose();
    router.push(entry.href);
  };

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      // The browser would only empty the box at first.
      event.preventDefault();
      return onClose();
    }
    if (event.key === "Backspace" && typed === "" && chosen) {
      return setChosen(null);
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
      if (isStart || isCurrent) open(active);
    }
  };

  const showsNothing =
    !isStart &&
    isCurrent &&
    !answer.isBusy &&
    !answer.error &&
    entries.length === 0 &&
    answer.nothing !== undefined;

  return (
    <Dialog title="Search" placement="top" onClose={onClose}>
      <div className="flex items-center gap-2">
        <div
          data-busy={isBusy || undefined}
          className="search-glow rounded-control min-w-0 flex-1 p-0.5"
        >
          <div className="bg-panel flex items-center gap-2 rounded-[12px] pl-3">
            <Sparkles
              size={20}
              aria-hidden
              className={isBusy ? "text-brand pulse-dot" : "text-brand"}
            />
            <input
              id={inputId}
              type="search"
              role="combobox"
              autoFocus
              autoComplete="off"
              maxLength={200}
              aria-label="Search everything"
              aria-expanded={entries.length > 0}
              aria-controls={listId}
              aria-activedescendant={active && `${listId}-${active.key}`}
              placeholder={
                chosen
                  ? `Search ${SEARCH_KINDS[chosen].label.toLowerCase()}…`
                  : "Ask for anything, such as “down links in Kochi”"
              }
              value={typed}
              onChange={(event) => setText(event.target.value)}
              onKeyDown={onKeyDown}
              className="min-h-12 min-w-0 flex-1 bg-transparent pr-3 text-base focus-visible:outline-none"
            />
          </div>
        </div>
        {/* Phones have no Escape key. */}
        <Button icon={X} onClick={onClose}>
          Close
        </Button>
      </div>
      <div className="mt-3">
        <SearchChips
          chips={answer.chips}
          chosen={read.kind}
          onChoose={choose}
        />
      </div>
      <div className="mt-2 flex flex-col gap-2">
        {!isStart && <QueryReading read={read} />}
        {!isStart && answer.summary && isCurrent && (
          <p role="status" className="fade-in text-ink-soft px-3 text-sm">
            {answer.summary}
          </p>
        )}
        {!isStart && answer.note && (
          <p className="text-ink-muted px-3 text-sm">{answer.note}</p>
        )}
      </div>
      <div className="mt-3 max-h-[55vh] overflow-y-auto">
        {!isStart && <ErrorAlert error={answer.error} />}
        {isBusy && entries.length === 0 && (
          <SearchThinking
            what={
              read.kind
                ? SEARCH_KINDS[read.kind].label.toLowerCase()
                : "everything"
            }
          />
        )}
        {showsNothing && (
          <p role="status" className="text-ink-muted px-3 py-2">
            {answer.nothing}
          </p>
        )}
        <SearchResults
          id={listId}
          sections={sections}
          search={isStart ? "" : read.text}
          activeKey={active?.key}
          onActivate={setChosenKey}
          onOpen={() => {
            remember();
            onClose();
          }}
          onShowKind={choose}
          onAsk={ask}
        />
      </div>
      {isStart && recent.length > 0 && (
        <div className="flex justify-end">
          <Button
            look="quiet"
            icon={Trash2}
            onClick={() => {
              setRecent([]);
              saveRecent([]);
            }}
          >
            Clear recent searches
          </Button>
        </div>
      )}
      <SearchFooter />
    </Dialog>
  );
}
