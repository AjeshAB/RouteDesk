import type { SearchKind } from "@/lib/api/generated";

import {
  FILLER_WORDS,
  KIND_WORDS,
  STATE_WORDS,
  type StateWord,
} from "./query-words";

/** What was made of a search typed in plain words. */
export interface ReadQuery {
  /** The words left to search for. Can be empty. */
  text: string;
  /** The kind the text asked for, or the chip that was chosen. */
  kind: SearchKind | null;
  /** Where the records should stand, such as down links or open tickets. */
  state: StateWord | null;
  /** Whether anything besides words to search was understood. */
  isPhrase: boolean;
}

/** A piece of the text: a word, or words in quotes that stay as they are. */
interface Piece {
  word: string;
  isQuoted: boolean;
}

function piecesOf(text: string): Piece[] {
  const pieces: Piece[] = [];
  for (const [, quoted, word] of text.matchAll(/"([^"]*)"?|(\S+)/g)) {
    if (quoted !== undefined) {
      if (quoted.trim())
        pieces.push({ word: `"${quoted.trim()}"`, isQuoted: true });
    } else if (word) {
      pieces.push({ word, isQuoted: false });
    }
  }
  return pieces;
}

/** The word as it is compared with the lists, without a comma or question mark. */
function plain(piece: Piece): string {
  return piece.isQuoted ? "" : piece.word.toLowerCase().replace(/[,.?!]+$/, "");
}

/**
 * Reads a search as a person would say it, such as "down links in Mysuru" or
 * "open tickets Sahya Schools". Names of kinds choose the kind, words such as
 * "down" or "open" say where the records stand, and small words such as "in"
 * are dropped. Everything else is searched for, as typed.
 *
 * With a `chosen` kind, only words of that kind are understood. Words in
 * double quotes are always searched for as they are, so "Live Wire" can still
 * be found.
 */
export function readQuery(typed: string, chosen: SearchKind | null): ReadQuery {
  const pieces = piecesOf(typed);
  const used = new Set<number>();
  let kind = chosen;

  // A kind named in the text, if no chip was chosen or it names the same one.
  pieces.forEach((piece, index) => {
    const named = KIND_WORDS[plain(piece)];
    if (!named || used.size > 0) return;
    if (chosen && named !== chosen) return;
    kind = named;
    used.add(index);
  });

  // Where it should stand. Phrases of two words are tried before single ones.
  let state: StateWord | null = null;
  for (let index = 0; index < pieces.length && !state; index++) {
    if (used.has(index)) continue;
    for (const size of [2, 1]) {
      const span = pieces.slice(index, index + size);
      if (span.length < size || span.some((_, at) => used.has(index + at))) {
        continue;
      }
      const words = span.map(plain);
      if (words.some((word) => !word)) continue;
      const phrase = words.join(" ");
      const fits = STATE_WORDS.filter((entry) => entry.words.includes(phrase));
      const found = kind
        ? fits.find((entry) => entry.kind === kind)
        : // Without a kind, only a word that belongs to a single kind.
          new Set(fits.map((entry) => entry.kind)).size === 1
          ? fits[0]
          : undefined;
      if (!found) continue;
      kind = found.kind;
      state = found.state;
      span.forEach((_, at) => used.add(index + at));
      break;
    }
  }

  const isPhrase = used.size > 0;
  const rest = pieces.filter(
    (piece, index) =>
      !used.has(index) && !(isPhrase && FILLER_WORDS.has(plain(piece))),
  );
  return {
    text: rest
      .map((piece) => (piece.isQuoted ? piece.word.slice(1, -1) : piece.word))
      .join(" "),
    kind,
    state,
    isPhrase,
  };
}
