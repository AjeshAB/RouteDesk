import { expect, test } from "vitest";

import { formatMoney, moneyToText, textToMoney } from "./money";

test("rupees are grouped the Indian way", () => {
  expect(formatMoney(1003000, "INR")).toBe("₹10,030.00");
  expect(formatMoney(12345678, "INR")).toBe("₹1,23,456.78");
});

test("typed amounts are read and written without losing anything", () => {
  expect(textToMoney("2,000")).toBe(200000);
  expect(textToMoney("19.99")).toBe(1999);
  expect(textToMoney("1.005")).toBeNull();
  expect(textToMoney("-5")).toBeNull();
  expect(textToMoney("")).toBeNull();
  expect(moneyToText(200050)).toBe("2000.50");
  expect(moneyToText(200000)).toBe("2000");
  expect(moneyToText(null)).toBe("");
});
