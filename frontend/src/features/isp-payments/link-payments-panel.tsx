"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import { useListFilters } from "@/lib/use-list-filters";

import { DueTable } from "./due-table";
import { PaymentTable } from "./payment-table";
import { useIspDues } from "./use-isp-dues";
import { useIspPayments } from "./use-isp-payments";

/** What the ISP of a link has to be paid and was paid. */
export function LinkPaymentsPanel({ linkId }: { linkId: string }) {
  return useCan("isp_payments.view") ? <Payments linkId={linkId} /> : null;
}

function Payments({ linkId }: { linkId: string }) {
  const { page, setPage } = useListFilters({});
  const dues = useIspDues({ link_id: linkId, days: 30 });
  const payments = useIspPayments({ link_id: linkId, page, page_size: 5 });
  return (
    <Panel title="ISP payments" description="Due until 30 days from now.">
      <ErrorAlert error={dues.error ?? payments.error} />
      {(dues.isPending || payments.isPending) && <Loading />}
      {dues.data && (
        <DueTable
          dues={dues.data.items}
          emptyMessage="Nothing has to be paid."
          isForLink
        />
      )}
      {payments.data && payments.data.total > 0 && (
        <>
          <h3 className="font-semibold">Paid before</h3>
          <PaymentTable
            payments={payments.data.items}
            emptyMessage="No payments yet."
          />
          <Pagination
            page={payments.data.page}
            pageSize={payments.data.page_size}
            total={payments.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
