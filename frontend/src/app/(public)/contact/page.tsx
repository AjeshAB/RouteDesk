import type { Metadata } from "next";

import { ContactPage } from "@/features/public-site/contact-page";
import { getSiteDetails } from "@/features/public-site/site-details.server";

export const metadata: Metadata = { title: "Contact" };

/** The contact form. */
export default function Contact() {
  return <ContactPage details={getSiteDetails()} />;
}
