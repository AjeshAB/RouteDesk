import { describe, expect, it } from "vitest";

import { NOT_CLOSED, TICKET_FIGURES } from "./ticket-figures";

describe("TICKET_FIGURES", () => {
  it("counts only tickets that are not closed", () => {
    for (const figure of TICKET_FIGURES) {
      const keepsClosedOut = figure.conditions.some(
        (condition) =>
          condition === NOT_CLOSED ||
          (condition.field === "status_group" &&
            condition.operator === "is_any_of" &&
            !condition.values?.includes("resolved")),
      );
      expect(keepsClosedOut, figure.key).toBe(true);
    }
  });

  it("has a different key for each figure", () => {
    const keys = TICKET_FIGURES.map((figure) => figure.key);
    expect(new Set(keys).size).toBe(keys.length);
  });
});
