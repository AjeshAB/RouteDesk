import { Ban, Check, PowerOff, Undo2, X } from "lucide-react";
import { expect, test } from "vitest";

import type { StageMove } from "@/lib/api/generated";

import { moveIcon } from "./move-icon";

const move = (to: StageMove["to"], needs_note: boolean): StageMove => ({
  label: "Move",
  needs_note,
  to,
});

test("gives steps forward a tick and steps back an arrow", () => {
  expect(moveIcon(move("installation", false))).toBe(Check);
  expect(moveIcon(move("feasibility", true))).toBe(Undo2);
});

test("shows endings as what they are", () => {
  expect(moveIcon(move("blocked", true))).toBe(Ban);
  expect(moveIcon(move("terminated", true))).toBe(PowerOff);
  expect(moveIcon(move("not_feasible", true))).toBe(X);
});
