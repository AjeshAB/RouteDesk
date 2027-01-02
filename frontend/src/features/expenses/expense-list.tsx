"use client";

import { Plus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ChoiceTabs } from "@/components/ui/choice-tabs";
import { DateRangeFilter } from "@/components/ui/date-range-filter";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { ListOptionFilter } from "@/features/lists/list-option-filter";
import { ProjectFilter } from "@/features/projects/project-filter";
import type { ExpenseKind } from "@/lib/api/generated";
import { useAddressFilters } from "@/lib/use-address-filters";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { ExpenseDialog } from "./expense-dialog";
import {
  EXPENSE_KINDS,
  EXPENSE_TYPES,
  useExpenseAccess,
} from "./expense-kinds";
import { ExpenseTable } from "./expense-table";
import { ExpenseTotals } from "./expense-totals";
import { useExpenseSummary } from "./use-expense-summary";
import { useExpenses } from "./use-expenses";

const NO_FILTERS = { search: "", type: "", project: "", from: "", to: "" };

/** Expenses of the office or of locations, with their sums. */
export function ExpenseList() {
  const may = useExpenseAccess();
  const kinds = EXPENSE_KINDS.filter(({ value }) => may(value, "view"));
  const { filters, setFilters, page, setPage } = useAddressFilters({
    ...NO_FILTERS,
    kind: kinds[0]?.value ?? "office",
  });
  const [isAdding, setIsAdding] = useState(false);
  const kind = filters.kind as ExpenseKind;
  const query = {
    kind,
    search: useDebouncedValue(filters.search) || undefined,
    type_id: filters.type || undefined,
    project_id: filters.project || undefined,
    from: filters.from || undefined,
    to: filters.to || undefined,
  };
  const expenses = useExpenses({ ...query, page });
  const summary = useExpenseSummary(query);
  const isFiltered = Object.keys(NO_FILTERS).some(
    (name) => filters[name as keyof typeof NO_FILTERS] !== "",
  );
  return (
    <>
      <div className="flex flex-wrap items-center justify-between gap-3">
        {kinds.length > 1 ? (
          <ChoiceTabs
            label="Show"
            options={kinds}
            value={kind}
            // Types and projects of one kind mean nothing to the other.
            onChange={(kind) => setFilters({ ...NO_FILTERS, kind })}
          />
        ) : (
          <span />
        )}
        {may(kind, "create") && (
          <Button icon={Plus} look="primary" onClick={() => setIsAdding(true)}>
            Add expense
          </Button>
        )}
      </div>
      <Panel>
        {summary.data && (
          <ExpenseTotals summary={summary.data} isFiltered={isFiltered} />
        )}
        <div className="flex flex-wrap items-center gap-3">
          <SearchInput
            label={
              kind === "office"
                ? "Search by description, payee or reference"
                : "Search by description, payee, location or project"
            }
            value={filters.search}
            onChange={(search) => setFilters({ search })}
          />
          <ListOptionFilter
            list={EXPENSE_TYPES[kind]}
            label="Type"
            anyLabel="Any type"
            value={filters.type}
            onChange={(type) => setFilters({ type })}
          />
          {kind === "location" && (
            <ProjectFilter
              value={filters.project}
              onChange={(project) => setFilters({ project })}
            />
          )}
          <DateRangeFilter
            from={filters.from}
            to={filters.to}
            onChange={setFilters}
          />
        </div>
        {expenses.isPending && <Loading />}
        <ErrorAlert error={expenses.error ?? summary.error} />
        {expenses.data && (
          <>
            <ExpenseTable
              kind={kind}
              expenses={expenses.data.items}
              emptyMessage={
                isFiltered ? "No expenses match." : "No expenses yet."
              }
            />
            <Pagination
              page={expenses.data.page}
              pageSize={expenses.data.page_size}
              total={expenses.data.total}
              onChange={setPage}
            />
          </>
        )}
      </Panel>
      {isAdding && (
        <ExpenseDialog kind={kind} onClose={() => setIsAdding(false)} />
      )}
    </>
  );
}
