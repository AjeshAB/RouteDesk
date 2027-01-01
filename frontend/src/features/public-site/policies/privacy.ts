import type { SiteDetails } from "../site-details";
import type { Policy } from "./policy";

/** The privacy policy. A draft: have a lawyer check it first. */
export function privacyFor(details: SiteDetails): Policy {
  return {
    title: "Privacy policy",
    intro:
      "This page says which personal details we keep, why, and what you can ask us to do with them.",
    sections: [
      {
        id: "what-we-collect",
        heading: "What we collect",
        text: "Names, email addresses and phone numbers of users and contacts, site addresses, and what you send through the contact form.",
      },
      {
        id: "why",
        heading: "Why we use it",
        text: "To run your links and tickets, send invoices, answer messages and keep the service secure.",
      },
      {
        id: "who-else",
        heading: "Who else sees it",
        text: "Only the ISPs and suppliers who need it to install or repair a link, and service providers who host the portal for us.",
      },
      {
        id: "how-long",
        heading: "How long we keep it",
        text: "For as long as you are a customer, and after that as long as the law asks us to.",
      },
      {
        id: "your-choices",
        heading: "Your choices",
        text: `You can ask to see, correct or delete your details by writing to ${details.email}.`,
      },
    ],
  };
}
