"use client";

import { ChoiceTabs } from "@/components/ui/choice-tabs";
import { replaceAddressQuery, useAddressQuery } from "@/lib/use-address-query";

import { DueTab } from "./due-tab";
import { PaidTab } from "./paid-tab";
import { RefundsTab } from "./refunds-tab";

const DUE = { value: "due", label: "Due", Content: DueTab };
const TABS = [
  DUE,
  { value: "paid", label: "Paid", Content: PaidTab },
  { value: "refunds", label: "Refunds", Content: RefundsTab },
];

/** What is due, what was paid and what comes back, one at a time. */
export function IspPaymentsTabs() {
  const name = useAddressQuery().get("tab");
  const { value, Content } = TABS.find((tab) => tab.value === name) ?? DUE;
  return (
    <>
      <ChoiceTabs
        label="Show"
        options={TABS}
        value={value}
        // The filters of one tab mean nothing to the others.
        onChange={(tab) => replaceAddressQuery(new URLSearchParams({ tab }))}
      />
      <Content />
    </>
  );
}
