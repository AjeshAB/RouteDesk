"use client";

import { Loading } from "./loading";
import { SearchInput } from "./search-input";

/** One result that can be picked. */
export interface PickerResult {
  id: string;
  label: string;
  description?: string;
}

interface SearchPickerProps {
  label: string;
  search: string;
  onSearch: (search: string) => void;
  /** Leave out while they load. */
  results: PickerResult[] | undefined;
  emptyMessage: string;
  onPick: (result: PickerResult) => void;
}

/** Finds one record among many, where a drop-down list would be too long. */
export function SearchPicker({
  label,
  search,
  onSearch,
  results,
  emptyMessage,
  onPick,
}: SearchPickerProps) {
  return (
    <div className="flex flex-col gap-2">
      <div className="flex">
        <SearchInput label={label} value={search} onChange={onSearch} />
      </div>
      {!results && <Loading />}
      {results?.length === 0 && (
        <p className="text-ink-muted px-3 py-2">{emptyMessage}</p>
      )}
      <ul className="flex flex-col">
        {results?.map((result) => (
          <li key={result.id}>
            <button
              type="button"
              onClick={() => onPick(result)}
              className="rounded-control hover:bg-well min-h-11 w-full px-3 py-2 text-left"
            >
              <span className="font-medium">{result.label}</span>
              {result.description && (
                <span className="text-ink-muted ml-2 text-sm">
                  {result.description}
                </span>
              )}
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
