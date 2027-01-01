import { describe, expect, it } from "vitest";

import { canReply } from "./can-reply";

const NOW = new Date("2027-01-10T12:00:00Z");

describe("canReply", () => {
  it("takes replies while the ticket is open", () => {
    expect(canReply({ status_group: "paused" }, NOW)).toBe(true);
  });

  it("takes replies to a closed ticket until the last day", () => {
    const closed = { status_group: "resolved" } as const;
    const until = (at: string) => ({ ...closed, can_reply_until: at });
    expect(canReply(until("2027-01-11T12:00:00Z"), NOW)).toBe(true);
    expect(canReply(until("2027-01-09T12:00:00Z"), NOW)).toBe(false);
    expect(canReply(closed, NOW)).toBe(false);
  });

  it("sends people to the ticket that goes on", () => {
    const merged = { status_group: "open", merged_into_id: "a" } as const;
    expect(canReply(merged, NOW)).toBe(false);
  });
});
