import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  getMailLog,
  getMailLogSummary,
  listMailLogs,
  type ListMailLogsData,
} from "@/lib/api/generated";

const MAIL_LOGS_KEY = ["mail-logs"] as const;

/** One page of the mail log, kept up to date while it is on screen. */
export function useMailLogs(query: NonNullable<ListMailLogsData["query"]>) {
  return useQuery({
    queryKey: [...MAIL_LOGS_KEY, "list", query],
    queryFn: () => unwrap(listMailLogs({ query })),
    placeholderData: keepPreviousData,
    refetchInterval: 30_000,
  });
}

/** One email of the log. */
export function useMailLog(id: string) {
  return useQuery({
    queryKey: [...MAIL_LOGS_KEY, "one", id],
    queryFn: () => unwrap(getMailLog({ path: { id } })),
  });
}

/** What the dashboard shows of the mail log. */
export function useMailLogSummary(isAllowed: boolean) {
  return useQuery({
    queryKey: [...MAIL_LOGS_KEY, "summary"],
    queryFn: () => unwrap(getMailLogSummary()),
    enabled: isAllowed,
    refetchInterval: 60_000,
  });
}
