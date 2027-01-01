import { SectionHeading } from "./section-heading";

/** What a team does today, and what changes with RouteDesk. */
const CHANGES = [
  {
    before:
      "Links, IPs and router passwords spread over spreadsheets and chats.",
    after:
      "Every project, location and link in one place, passwords encrypted.",
  },
  {
    before: "The customer calls first to say their branch is offline.",
    after:
      "A ticket is raised for the Network team as soon as a link goes down.",
  },
  {
    before: "ISP bills are missed and customer invoices are late.",
    after: "ISP payments and GST invoices are worked out and due on time.",
  },
];

/** Three problems that RouteDesk takes away. */
export function BeforeAfter() {
  return (
    <section className="mx-auto max-w-[70rem] px-6 py-[72px]">
      <SectionHeading
        label="Why RouteDesk"
        title="What changes when RouteDesk runs your links"
        isCentred
      />
      <div className="grid grid-cols-[repeat(auto-fit,minmax(18.75rem,1fr))] gap-4">
        {CHANGES.map((change) => (
          <div
            key={change.after}
            className="site-reveal border-line bg-panel overflow-hidden rounded-2xl border"
          >
            <div className="bg-well px-5 py-5">
              <Label>Before</Label>
              <p className="text-ink-soft mt-1">{change.before}</p>
            </div>
            <div className="px-5 py-5">
              <Label isBrand>With RouteDesk</Label>
              <p className="mt-1 font-semibold">{change.after}</p>
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}

function Label({
  isBrand = false,
  children,
}: {
  isBrand?: boolean;
  children: string;
}) {
  return (
    <span
      className={`text-xs font-bold tracking-[0.06em] uppercase ${isBrand ? "text-brand" : "text-ink-muted"}`}
    >
      {children}
    </span>
  );
}
