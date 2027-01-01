"use client";

import { Download } from "lucide-react";

import { Button } from "@/components/ui/button";
import { ChoiceTabs } from "@/components/ui/choice-tabs";
import { DateRangeFilter } from "@/components/ui/date-range-filter";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SectionTabs } from "@/components/ui/section-tabs";
import { Select } from "@/components/ui/select";
import { useCan } from "@/features/auth/current-user-provider";
import { IspFilter } from "@/features/isps/isp-filter";
import { ProjectFilter } from "@/features/projects/project-filter";
import type { DateBasis, ReportGrouping } from "@/lib/api/generated";
import { today } from "@/lib/format/date";
import { useAddressFilters } from "@/lib/use-address-filters";

import { EntryTable } from "./entry-table";
import { GroupTable } from "./group-table";
import { BASES, GROUPINGS } from "./report-choices";
import { periodDays, PERIODS, type Period } from "./report-period";
import { ReportTotals } from "./report-totals";
import { useExportReport } from "./use-export-report";
import { useReport } from "./use-report";
import { useReportEntries } from "./use-report-entries";

/** Income, costs and margin, with what is behind them. */
export function FinanceReport() {
  const canExport = useCan("reports.export");
  const { filters, setFilters, page, setPage } = useAddressFilters({
    period: "30",
    from: "",
    to: "",
    basis: "due",
    project: "",
    isp: "",
    group: "project",
  });
  const filter = {
    ...periodDays(filters.period as Period, today(), filters),
    basis: filters.basis as DateBasis,
    project_id: filters.project || undefined,
    isp_id: filters.isp || undefined,
  };
  const query = { ...filter, group_by: filters.group as ReportGrouping };
  const report = useReport(query);
  const entries = useReportEntries({ ...filter, page });
  const download = useExportReport();
  const grouping = GROUPINGS.find(({ value }) => value === filters.group);
  return (
    <>
      <PageHeader
        title="Reports"
        description="What came in, what it cost and what is left, before tax."
        actions={
          canExport && (
            <Button
              isBusy={download.isPending}
              onClick={() => download.mutate(query)}
            >
              <Download size={18} aria-hidden />
              Excel
            </Button>
          )
        }
      />
      <ErrorAlert error={download.error} />
      <ChoiceTabs
        label="Time"
        options={PERIODS}
        value={filters.period as Period}
        onChange={(period) => setFilters({ period, from: "", to: "" })}
      />
      <Panel>
        <div className="flex flex-wrap items-center gap-3">
          <Select
            aria-label="Based on"
            className="sm:max-w-60"
            value={filters.basis}
            onChange={(basis) => setFilters({ basis })}
            options={BASES.map(({ value, label }) => ({
              value,
              label: `By ${label.toLowerCase()}`,
            }))}
          />
          <ProjectFilter
            value={filters.project}
            onChange={(project) => setFilters({ project })}
          />
          <IspFilter
            value={filters.isp}
            onChange={(isp) => setFilters({ isp })}
          />
          {filters.period === "custom" && (
            <DateRangeFilter
              from={filters.from}
              to={filters.to}
              onChange={setFilters}
            />
          )}
        </div>
        <p className="text-ink-muted">
          {BASES.find(({ value }) => value === filters.basis)?.hint}
        </p>
        {report.isPending && <Loading />}
        <ErrorAlert error={report.error} />
        {report.data?.totals.map((sums) => (
          <ReportTotals key={sums.currency} sums={sums} />
        ))}
      </Panel>
      {report.data && !report.error && (
        <SectionTabs
          label="Parts of the report"
          sections={[
            {
              key: "sums",
              label: "Sums",
              content: (
                <Panel
                  title="Sums"
                  actions={
                    <ChoiceTabs
                      label="Add up by"
                      options={GROUPINGS}
                      value={filters.group as ReportGrouping}
                      onChange={(group) => setFilters({ group })}
                    />
                  }
                >
                  <GroupTable
                    name={grouping?.label ?? "Group"}
                    groups={report.data.groups}
                  />
                </Panel>
              ),
            },
            {
              key: "entries",
              label: "Entries",
              isHidden: !entries.data?.total,
              content: entries.data && (
                <Panel title="Entries">
                  <EntryTable
                    entries={entries.data.items}
                    page={entries.data.page}
                  />
                  <Pagination
                    page={entries.data.page}
                    pageSize={entries.data.page_size}
                    total={entries.data.total}
                    onChange={setPage}
                  />
                </Panel>
              ),
            },
          ]}
        />
      )}
    </>
  );
}
