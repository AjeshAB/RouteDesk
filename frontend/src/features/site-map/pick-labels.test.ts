import { expect, test } from "vitest";

import { pickLabels } from "./pick-labels";

const label = (text: string, x: number, y = 0) => ({
  item: text,
  text,
  at: { x, y },
});

test("leaves out names that would cover a name or a marker", () => {
  const labels = [
    label("Mumbai", 0),
    label("Thane", 20),
    label("Pune", 100),
    label("Nashik", 200),
    label("Surat", 0, 40),
  ];
  expect(pickLabels(labels, [{ x: 100, y: 10 }], 10)).toEqual([
    "Mumbai",
    "Nashik",
    "Surat",
  ]);
  expect(pickLabels(labels, [], 1)).toEqual(["Mumbai"]);
});
