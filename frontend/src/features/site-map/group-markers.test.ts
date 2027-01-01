import { expect, test } from "vitest";

import { groupMarkers } from "./group-markers";

test("joins what would overlap and keeps the rest apart", () => {
  const at = (x: number) => ({ x, y: 0 });
  const items = [at(0), at(50), at(20), at(75), at(200)];
  expect(groupMarkers(items, (item) => item, 30)).toEqual([
    [at(0), at(20)],
    [at(50), at(75)],
    [at(200)],
  ]);
});
