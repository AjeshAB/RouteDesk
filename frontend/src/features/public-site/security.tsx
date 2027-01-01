import { ShieldCheck } from "lucide-react";

import { SectionHeading } from "./section-heading";

const SAFEGUARDS = [
  {
    title: "Roles by module",
    text: "Any mix of permissions for staff, and customers limited to their own projects.",
  },
  {
    title: "Encrypted passwords",
    text: "Router, Wi-Fi and portal passwords are encrypted, with a record of who looked.",
  },
  {
    title: "Full history",
    text: "Every change to a record is kept, with who made it and when.",
  },
  {
    title: "Logged-in devices",
    text: "Admins see every signed-in device and can log any of them out.",
  },
];

/** How RouteDesk keeps data to the people who should see it. */
export function Security() {
  return (
    <section className="mx-auto max-w-[70rem] px-6 py-[88px]">
      <SectionHeading
        label="Security"
        title="Built so the right people see the right things"
      />
      <div className="grid grid-cols-[repeat(auto-fit,minmax(15rem,1fr))] gap-3.5">
        {SAFEGUARDS.map((safeguard) => (
          <div
            key={safeguard.title}
            className="site-reveal border-line bg-panel flex flex-col gap-2 rounded-[20px] border p-5"
          >
            <span className="bg-brand-soft text-brand-dark grid size-10 place-items-center rounded-xl">
              <ShieldCheck size={20} aria-hidden />
            </span>
            <strong>{safeguard.title}</strong>
            <span className="text-ink-soft">{safeguard.text}</span>
          </div>
        ))}
      </div>
    </section>
  );
}
