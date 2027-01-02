import { describe, expect, it } from "vitest";

import type { MailLog } from "@/lib/api/generated";

import {
  describeDetail,
  describeRecipient,
  describeSender,
} from "./mail-log-labels";

const BASE: MailLog = {
  id: "00000000-0000-0000-0000-000000000001",
  direction: "sent",
  kind: "ticket",
  detail: "replied",
  from_address: "support@example.com",
  to_address: "anu@example.com",
  subject: "[T-1] No internet",
  status: "sent",
  tries: 1,
  problem: null,
  ticket_id: null,
  ticket_code: null,
  project_id: null,
  project_name: null,
  created_at: "2027-01-02T08:00:00Z",
  updated_at: "2027-01-02T08:00:00Z",
  sent_at: "2027-01-02T08:00:00Z",
};

describe("describeDetail", () => {
  it("names the event of a ticket email", () => {
    expect(describeDetail(BASE)).toBe("You or a rule reply");
  });

  it("says what became of an email that came in", () => {
    const log = { ...BASE, direction: "received", detail: "ticket" } as const;
    expect(describeDetail(log)).toBe("New ticket");
  });

  it("writes other details as words", () => {
    const log = { ...BASE, kind: "alert", detail: "link_down" } as const;
    expect(describeDetail(log)).toBe("link down");
  });

  it("has nothing to add without a detail", () => {
    expect(describeDetail({ ...BASE, detail: null })).toBeNull();
  });
});

describe("describeSender", () => {
  it("names the address", () => {
    expect(describeSender(BASE)).toBe("support@example.com");
  });

  it("explains a sent email without a mail server", () => {
    expect(describeSender({ ...BASE, from_address: null })).toMatch(
      /No mail server/,
    );
  });

  it("explains one that has not gone yet", () => {
    const log = { ...BASE, from_address: null, status: "queued" } as const;
    expect(describeSender(log)).toBe("Not sent yet");
  });
});

describe("describeRecipient", () => {
  it("names the helpdesk for an email that came in", () => {
    const log = { ...BASE, direction: "received", to_address: null } as const;
    expect(describeRecipient(log)).toBe("Helpdesk mailbox");
  });
});
