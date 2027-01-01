import { splitMatches } from "./split-matches";

/** A text in which the words of a search stand out. */
export function Highlight({ text, search }: { text: string; search: string }) {
  return splitMatches(text, search).map((part, index) =>
    part.isMatch ? (
      <mark
        key={index}
        className="bg-transparent text-inherit underline decoration-2 underline-offset-2"
      >
        {part.text}
      </mark>
    ) : (
      part.text
    ),
  );
}
