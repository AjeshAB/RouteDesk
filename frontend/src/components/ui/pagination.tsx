import { ChevronLeft, ChevronRight } from "lucide-react";

import { Button } from "./button";

interface PaginationProps {
  page: number;
  pageSize: number;
  total: number;
  onChange: (page: number) => void;
}

/** Moves through a long list. Hidden when everything fits on one page. */
export function Pagination({
  page,
  pageSize,
  total,
  onChange,
}: PaginationProps) {
  const pages = Math.ceil(total / pageSize);
  if (pages <= 1 && page === 1) return null;
  return (
    <nav
      aria-label="Pages"
      className="flex flex-wrap items-center justify-between gap-3"
    >
      <span className="text-ink-muted">
        Page {page} of {Math.max(pages, 1)}, {total} in total
      </span>
      <span className="flex gap-2">
        <Button
          icon={ChevronLeft}
          disabled={page <= 1}
          onClick={() => onChange(page - 1)}
        >
          Previous
        </Button>
        <Button
          icon={ChevronRight}
          disabled={page >= pages}
          onClick={() => onChange(page + 1)}
        >
          Next
        </Button>
      </span>
    </nav>
  );
}
