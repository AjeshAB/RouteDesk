import type { SearchHit, SearchKind } from "@/lib/api/generated";

import { Highlight } from "./highlight";
import { HitStatus } from "./hit-status";

/** What a match is, where it belongs and why it was found. */
export function HitSummary({
  kind,
  hit,
  search,
}: {
  kind: SearchKind;
  hit: SearchHit;
  search: string;
}) {
  return (
    <>
      <span className="min-w-0 flex-1">
        <span className="block font-medium break-words">
          <Highlight text={hit.title} search={search} />
          {hit.code && (
            <span className="ml-2 text-sm font-normal">
              <Highlight text={hit.code} search={search} />
            </span>
          )}
        </span>
        {hit.context && (
          <span className="block text-sm break-words">
            <Highlight text={hit.context} search={search} />
          </span>
        )}
        {hit.reason && (
          <span className="block text-sm break-words">
            {hit.reason.label}:{" "}
            <Highlight text={hit.reason.value} search={search} />
          </span>
        )}
      </span>
      {hit.status && <HitStatus kind={kind} status={hit.status} />}
    </>
  );
}
