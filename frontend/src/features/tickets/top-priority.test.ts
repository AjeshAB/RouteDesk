import { expect, test } from "vitest";

import type { TicketPriority } from "@/lib/api/generated";

import { topPriority } from "./top-priority";

function priority(name: string, position: number, is_active = true) {
  return {
    id: name,
    name,
    position,
    is_active,
    colour: "red",
  } as TicketPriority;
}

test("the top priority is the first active one", () => {
  const priorities = [
    priority("Low", 3),
    priority("Emergency", 0, false),
    priority("Urgent", 1),
    priority("Normal", 2),
  ];
  expect(topPriority(priorities)?.name).toBe("Urgent");
});

test("there is none without an active priority", () => {
  expect(topPriority([priority("Old", 0, false)])).toBeUndefined();
  expect(topPriority([])).toBeUndefined();
});
