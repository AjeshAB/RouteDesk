import type {
  IspDue,
  IspPaymentDetails,
  IspPaymentInput,
  PaymentMethod,
} from "@/lib/api/generated";
import { today } from "@/lib/format/date";

import { duePlace } from "./due-selection";

/** One line of a payment while it is typed. */
export interface LineValues {
  chargeId: string;
  /** What it is for, such as "Static IP, Kochi, K-0001". */
  label: string;
  periodStart: string;
  periodEnd: string;
  net: number | null;
  tax: number | null;
}

/** A payment while it is typed. */
export interface PaymentValues {
  ispId: string;
  paidOn: string;
  method: PaymentMethod;
  reference: string;
  billNumber: string;
  billedOn: string;
  withheld: number | null;
  note: string;
  lines: LineValues[];
}

/** Starts a payment for what is due, with the amounts that are expected. */
export function paymentForDues(dues: IspDue[]): PaymentValues {
  return {
    ispId: dues.find((due) => due.isp_id)?.isp_id ?? "",
    paidOn: today(),
    method: "bank_transfer",
    reference: "",
    billNumber: "",
    billedOn: "",
    withheld: null,
    note: "",
    lines: dues.map((due) => ({
      chargeId: due.charge_id,
      label: `${due.description}, ${duePlace(due)}`,
      periodStart: due.period_start,
      periodEnd: due.period_end,
      net: due.net,
      tax: due.tax,
    })),
  };
}

/** Opens a payment for a correction. */
export function paymentToValues(payment: IspPaymentDetails): PaymentValues {
  return {
    ispId: payment.isp_id ?? "",
    paidOn: payment.paid_on,
    method: payment.method ?? "other",
    reference: payment.reference ?? "",
    billNumber: payment.bill_number ?? "",
    billedOn: payment.billed_on ?? "",
    withheld: payment.withheld || null,
    note: payment.note ?? "",
    lines: payment.lines.map((line) => ({
      chargeId: line.charge_id,
      label: `${line.description}, ${line.place}`,
      periodStart: line.period_start,
      periodEnd: line.period_end,
      net: line.net,
      tax: line.tax,
    })),
  };
}

/** Turns what was typed into what the API expects. */
export function valuesToPayment(values: PaymentValues): IspPaymentInput {
  return {
    isp_id: values.ispId,
    paid_on: values.paidOn,
    method: values.method,
    reference: values.reference,
    bill_number: values.billNumber,
    billed_on: values.billedOn || null,
    withheld: values.withheld ?? 0,
    note: values.note,
    lines: values.lines.map((line) => ({
      charge_id: line.chargeId,
      period_start: line.periodStart,
      period_end: line.periodEnd,
      net: line.net ?? 0,
      tax: line.tax ?? 0,
    })),
  };
}

/** What the ISP receives: everything without the tax that we hold back. */
export function amountToSend(values: PaymentValues): number {
  const total = values.lines.reduce(
    (sum, line) => sum + (line.net ?? 0) + (line.tax ?? 0),
    0,
  );
  return total - (values.withheld ?? 0);
}
