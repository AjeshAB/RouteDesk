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

/** A table that scrolls sideways on narrow screens. The first column names the row. */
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
    <div className="overflow-x-auto">
      <table className="w-full min-w-[44rem] text-left">
        <caption className="sr-only">{caption}</caption>
        <thead>
          <tr className="text-ink-muted text-sm">
            {selection && (
              <td className="border-line w-10 border-b px-3">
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
                className="border-line border-b px-3 py-2.5 font-medium"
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
                    className="px-3 py-3 font-normal"
                  >
                    {column.render(row)}
                  </th>
                ) : (
                  <td key={column.header} className="px-3 py-3">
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
