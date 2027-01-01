import { expect, test } from "vitest";

import { segments } from "./segments";

test("breaks the line where values or times are missing", () => {
  const points = [
    { at: 0, value: 1 },
    { at: 5, value: 2 },
    { at: 10, value: null },
    { at: 15, value: 3 },
    { at: 40, value: 4 },
  ];
  const pieces = segments(points, 5).map((piece) => piece.map(({ at }) => at));
  expect(pieces).toEqual([[0, 5], [15], [40]]);
});
