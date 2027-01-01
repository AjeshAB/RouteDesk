import type { PaymentMethod } from "@/lib/api/generated";

/** What each way to pay is called. */
export const PAYMENT_METHODS: Record<PaymentMethod, string> = {
  bank_transfer: "Bank transfer",
  upi: "UPI",
  cheque: "Cheque",
  card: "Card",
  cash: "Cash",
  other: "Other",
};
