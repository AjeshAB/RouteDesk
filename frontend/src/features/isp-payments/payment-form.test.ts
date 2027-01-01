import { describe, expect, it } from "vitest";

import type { IspDue } from "@/lib/api/generated";

import { amountToSend, paymentForDues, valuesToPayment } from "./payment-form";

const due: IspDue = {
  charge_id: "charge",
  currency: "INR",
  description: "Static IP",
  due_on: "2027-01-01",
  is_first: false,
  is_overdue: false,
  isp_id: "jio",
  link_code: "K-0001",
  location_name: "Kochi",
  net: 100_000,
  period_end: "2027-01-31",
  period_start: "2027-01-01",
  project_id: "acme",
  project_name: "Acme",
  starts_on: "2027-01-01",
  tax: 18_000,
  type_id: "type",
};

describe("paymentForDues", () => {
  it("takes the expected amounts and the ISP of any line", () => {
    const values = paymentForDues([{ ...due, isp_id: null }, due]);
    expect(values.ispId).toBe("jio");
    expect(values.lines[1]).toMatchObject({
      label: "Static IP, Kochi, K-0001",
      net: 100_000,
      tax: 18_000,
    });
    expect(valuesToPayment(values).billed_on).toBeNull();
  });
});

describe("amountToSend", () => {
  it("leaves out income tax that is held back and empty amounts", () => {
    const values = paymentForDues([due]);
    const [line] = values.lines;
    const empty = { ...line!, net: null, tax: null };
    const lines = [line!, empty];
    expect(amountToSend({ ...values, lines, withheld: 10_000 })).toBe(108_000);
  });
});
