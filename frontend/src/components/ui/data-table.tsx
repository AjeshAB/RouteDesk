import type { ReactNode } from "react";

import { Checkbox } from "./checkbox";

/** One column of a table. */
export interface Column<Row> {
  header: string;
  render: (row: Row) => ReactNode;
}

/** Rows that are ticked, for doing something with all of them. */
export interface RowSelection<Row> {
  /** Keys of the ticked rows. */
  keys: string[];
  /** Names a row for screen readers. */
  nameOf: (row: Row) => string;
  onChange: (keys: string[]) => void;
}

interface DataTableProps<Row> {
  /** Says what the table lists, for screen readers. */
  caption: string;
  columns: Column<Row>[];
  rows: Row[];
  rowKey: (row: Row) => string;
  /** Shown instead of the table when there are no rows. */
  emptyMessage: string;
  /** Adds a tick box to each row. */
  selection?: RowSelection<Row>;
}

/**
 * A table that scrolls sideways on narrow screens. The first column names the
 * row. On wide screens a long one scrolls below its headings, so that these, the
 * filters and the page buttons stay in view.
 */
export function DataTable<Row>({
  caption,
  columns,
  rows,
  rowKey,
  emptyMessage,
  selection,
}: DataTableProps<Row>) {
  if (rows.length === 0) {
    return <p className="text-ink-muted py-8 text-center">{emptyMessage}</p>;
  }
  const keys = rows.map(rowKey);
  const ticked = keys.filter((key) => selection?.keys.includes(key));
  return (
    <div className="relative overflow-x-auto lg:max-h-[max(24rem,calc(100dvh-19rem))] lg:overflow-y-auto">
      <table className="w-full min-w-[44rem] text-left">
        <caption className="sr-only">{caption}</caption>
        <thead className="bg-panel sticky top-0 z-[1] shadow-[inset_0_-1px_0_var(--color-line)]">
          <tr className="text-ink-muted text-sm">
            {selection && (
              <td className="w-10 px-3">
                <Checkbox
                  label={<span className="sr-only">Select all rows</span>}
                  isChecked={ticked.length === keys.length}
                  isPartlyChecked={ticked.length > 0}
                  onChange={(isChecked) =>
                    selection.onChange(isChecked ? keys : [])
                  }
                />
              </td>
            )}
            {columns.map((column) => (
              <th
                key={column.header}
                scope="col"
                className="px-3 py-2 font-medium"
              >
                {column.header}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr
              key={rowKey(row)}
              className="border-line hover:bg-well border-b last:border-0"
            >
              {selection && (
                <td className="w-10 px-3">
                  <Checkbox
                    label={
                      <span className="sr-only">
                        Select {selection.nameOf(row)}
                      </span>
                    }
                    isChecked={ticked.includes(rowKey(row))}
                    onChange={(isChecked) =>
                      selection.onChange(
                        isChecked
                          ? [...ticked, rowKey(row)]
                          : ticked.filter((key) => key !== rowKey(row)),
                      )
                    }
                  />
                </td>
              )}
              {columns.map((column, index) =>
                index === 0 ? (
                  <th
                    key={column.header}
                    scope="row"
                    // On a phone, names would be squeezed into one word a line.
                    className="px-3 py-2 font-normal max-sm:min-w-44"
                  >
                    {column.render(row)}
                  </th>
                ) : (
                  <td key={column.header} className="px-3 py-2">
                    {column.render(row)}
                  </td>
                ),
              )}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
