import { SectionHeading } from "./section-heading";

const STEPS = [
  { title: "Link requested", team: "Sales" },
  { title: "Feasibility checked", team: "Feasibility team" },
  { title: "Installed", team: "Delivery team" },
  { title: "Network check", team: "Network team" },
  { title: "Live and monitored", team: "Pinged every minute" },
];

/** How a new connection moves from team to team, with a line that fills. */
export function ConnectionSteps() {
  return (
    <section className="mx-auto max-w-[70rem] px-6 pb-[88px]">
      <SectionHeading
        label="How it works"
        title="A new connection, from request to live"
        isCentred
      />
      <div className="relative">
        <div
          aria-hidden
          className="bg-line absolute inset-x-[4%] top-[27px] hidden h-1 rounded lg:block"
        />
        <div
          aria-hidden
          className="site-progress bg-brand absolute inset-x-[4%] top-[27px] hidden h-1 origin-left rounded lg:block"
        />
        <ol className="relative grid grid-cols-[repeat(auto-fit,minmax(10.5rem,1fr))] gap-4">
          {STEPS.map((step, index) => (
            <li
              key={step.title}
              className="site-reveal flex flex-col items-center gap-2.5 text-center"
            >
              <span className="border-brand bg-panel text-brand grid size-[58px] place-items-center rounded-full border-[3px] text-xl font-bold">
                {index + 1}
              </span>
              <strong className="text-[17px]">{step.title}</strong>
              <span className="text-ink-muted text-sm">{step.team}</span>
            </li>
          ))}
        </ol>
      </div>
    </section>
  );
}
