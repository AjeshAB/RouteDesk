/** A piece of a text, and whether it is one of the words searched for. */
export interface TextPart {
  text: string;
  isMatch: boolean;
}

/** Splits a text where the words of a search are, to make them stand out. */
export function splitMatches(text: string, search: string): TextPart[] {
  const words = search.split(/\s+/).filter(Boolean);
  if (words.length === 0) return [{ text, isMatch: false }];
  // The longest first, so that "kochi" wins over "ko".
  words.sort((a, b) => b.length - a.length);
  const pattern = words.map((word) =>
    word.replace(/[\\^$.*+?()[\]{}|]/g, "\\$&"),
  );
  return (
    text
      // With one group, every second piece is a match.
      .split(new RegExp(`(${pattern.join("|")})`, "gi"))
      .map((piece, index) => ({ text: piece, isMatch: index % 2 === 1 }))
      .filter((part) => part.text !== "")
  );
}
