import type { SiteDetails } from "../site-details";
import type { Policy } from "./policy";

/** The terms and conditions. A draft: have a lawyer check it first. */
export function termsFor(details: SiteDetails): Policy {
  return {
    title: "Terms and conditions",
    intro: `These terms apply when you use RouteDesk, the portal of ${details.companyName} for customers and staff.`,
    sections: [
      {
        id: "who-we-are",
        heading: "Who we are",
        text: `${details.companyName}, ${details.address}, provides managed internet services and the RouteDesk portal.`,
      },
      {
        id: "your-account",
        heading: "Your account",
        text: "Keep your login to yourself. You are responsible for what is done with it, and you tell us at once if someone else may know it.",
      },
      {
        id: "fair-use",
        heading: "Fair use",
        text: "Do not try to reach data that is not yours, slow the service down or use it against the law.",
      },
      {
        id: "service",
        heading: "Service and monitoring",
        text: "We aim to keep the portal and monitoring running at all times, but cannot promise that they never stop.",
      },
      {
        id: "payment",
        heading: "Payment",
        text: "Invoices are due by the date on them. Prices and taxes are those in your order.",
      },
      {
        id: "law",
        heading: "Law and disputes",
        text: `These terms follow the law of India. Courts in ${details.courtCity} decide disputes.`,
      },
    ],
  };
}
