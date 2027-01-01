import type { SiteDetails } from "../site-details";
import type { Policy } from "./policy";

/**
 * The refund and cancellation policy. A draft: have a lawyer check it first,
 * and fill in the notice period and the days a refund takes.
 */
export function refundFor(details: SiteDetails): Policy {
  return {
    title: "Refund and cancellation policy",
    intro: "How to cancel a link or the service, and when money is paid back.",
    sections: [
      {
        id: "cancelling",
        heading: "Cancelling a link",
        text: "Tell us in writing [notice period] before the date you want a link to end.",
      },
      {
        id: "not-feasible",
        heading: "Links that cannot be installed",
        text: "If a site turns out not to be feasible, we refund what you paid for that link in advance.",
      },
      {
        id: "used",
        heading: "Charges already used",
        text: "Periods that have started, and one-time installation charges after installation, are not refunded.",
      },
      {
        id: "how-paid",
        heading: "How refunds are paid",
        text: "Refunds go back the way you paid, within [number] working days of our approval.",
      },
      {
        id: "ask-us",
        heading: "Ask us",
        text: `Write to ${details.email} with the location and link, and we will confirm what applies.`,
      },
    ],
  };
}
