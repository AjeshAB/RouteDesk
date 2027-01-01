import { Mail, MapPin, Phone } from "lucide-react";
import type { ReactNode } from "react";

import { ContactForm } from "./contact-form";
import type { SiteDetails } from "./site-details";

/** The contact page: how to reach the company, and the form. */
export function ContactPage({ details }: { details: SiteDetails }) {
  return (
    <div className="mx-auto flex max-w-[70rem] flex-wrap items-start gap-10 px-6 pt-14 pb-[72px]">
      <div className="flex min-w-0 flex-[1_1_22rem] flex-col gap-5">
        <h1 className="text-[44px] leading-[1.1] font-semibold tracking-[-0.02em]">
          Talk to us
        </h1>
        <p className="text-ink-soft text-[17px]">
          Tell us how many sites and links you look after. Your message goes
          straight to our sales team, who answer by email.
        </p>
        <div className="border-line bg-panel flex flex-col gap-3 rounded-[20px] border p-5">
          <Detail icon={<Mail size={18} />} label="Email">
            {details.email}
          </Detail>
          <Detail icon={<Phone size={18} />} label="Phone">
            {details.phone}
          </Detail>
          <Detail icon={<MapPin size={18} />} label="Office">
            {details.address}
          </Detail>
        </div>
      </div>
      <div className="border-line bg-panel min-w-0 flex-[1_1_30rem] rounded-[20px] border p-7">
        <ContactForm />
      </div>
    </div>
  );
}

function Detail({
  icon,
  label,
  children,
}: {
  icon: ReactNode;
  label: string;
  children: string;
}) {
  return (
    <div className="flex items-center gap-3">
      <span
        aria-hidden
        className="bg-brand-soft text-brand-dark grid size-10 shrink-0 place-items-center rounded-xl"
      >
        {icon}
      </span>
      <div>
        <div className="text-ink-muted text-[13px]">{label}</div>
        <div className="font-semibold">{children}</div>
      </div>
    </div>
  );
}
