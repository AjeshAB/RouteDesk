import { SectionHeading } from "./section-heading";

const PORTALS = [
  {
    audience: "For your customers",
    badge: "bg-brand-soft text-brand-dark",
    title: "Their sites, links, tickets and invoices",
    points: [
      "A dashboard that refreshes by itself",
      "Raise and answer tickets, add files",
      "Invoices by location, paid or unpaid",
      "No internal notes, costs or passwords",
    ],
  },
  {
    audience: "For your staff",
    badge: "bg-info-soft text-info",
    title: "Projects, monitoring, tickets and finance",
    points: [
      "Projects, locations and links with about 65 details each",
      "The live view, NOC wall and uptime reports",
      "ISP payments, expenses and margin reports",
      "Roles chosen module by module",
    ],
  },
];

/** The customer portal and the operations portal, side by side. */
export function Portals() {
  return (
    <section
      id="portals"
      className="border-line bg-panel scroll-mt-24 border-y"
    >
      <div className="mx-auto max-w-[70rem] px-6 py-20">
        <SectionHeading
          label="One login"
          title="Two portals, each showing the right things"
        />
        <div className="grid grid-cols-[repeat(auto-fit,minmax(20rem,1fr))] gap-4">
          {PORTALS.map((portal) => (
            <div
              key={portal.audience}
              className="site-reveal border-line bg-ground flex flex-col gap-3.5 rounded-[18px] border p-7"
            >
              <span
                className={`self-start rounded-full px-3 py-1.5 text-[13px] font-bold ${portal.badge}`}
              >
                {portal.audience}
              </span>
              <h3 className="text-2xl font-semibold">{portal.title}</h3>
              <ul className="text-ink-soft flex list-disc flex-col gap-1.5 pl-5">
                {portal.points.map((point) => (
                  <li key={point}>{point}</li>
                ))}
              </ul>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
