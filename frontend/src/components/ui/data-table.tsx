import type { ReactNode } from "react";

/** One column of a table. */
export interface Column<Row> {
  header: string;
  render: (row: Row) => ReactNode;
}

interface DataTableProps<Row> {
  /** Says what the table lists, for screen readers. */
  caption: string;
  columns: Column<Row>[];
  rows: Row[];
  rowKey: (row: Row) => string;
  /** Shown instead of the table when there are no rows. */
  emptyMessage: string;
}

/** A table that scrolls sideways on narrow screens. The first column names the row. */
export function DataTable<Row>({
  caption,
  columns,
  rows,
  rowKey,
  emptyMessage,
}: DataTableProps<Row>) {
  if (rows.length === 0) {
    return <p className="text-ink-muted py-8 text-center">{emptyMessage}</p>;
  }
  return (
    <div className="overflow-x-auto">
      <table className="w-full min-w-[44rem] text-left">
        <caption className="sr-only">{caption}</caption>
        <thead>
          <tr className="text-ink-muted text-sm">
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
