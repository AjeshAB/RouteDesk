import { expect, test } from "vitest";

import { taxTotals } from "./tax-totals";

test("each tax is added up by name and rate", () => {
  const cgst = { name: "CGST", rate_bp: 900, amount: 54000 };
  const sgst = { name: "SGST", rate_bp: 900, amount: 54000 };
  const other = { name: "CGST", rate_bp: 250, amount: 100 };
  expect(
    taxTotals([
      { taxes: [cgst, sgst] },
      { taxes: [cgst, sgst] },
      { taxes: [other] },
    ]),
  ).toEqual([{ ...cgst, amount: 108000 }, { ...sgst, amount: 108000 }, other]);
});
