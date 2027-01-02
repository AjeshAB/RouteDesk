import { Activity, Folder, Receipt, Ticket } from "lucide-react";

import { classNames } from "@/lib/class-names";

import { BeatStrip } from "./beat-strip";

type LinkState = "up" | "weak" | "down";

/** One made-up row of the live view. */
interface SampleLink {
  location: string;
  role: string;
  isp: string;
  latency: string;
  loss: string;
  checks: string;
  state: LinkState;
  speed: string;
}

const SAMPLE_LINKS: SampleLink[] = [
  {
    location: "Head office",
    role: "Primary",
    isp: "Example Fibre",
    latency: "4 ms",
    loss: "0%",
    checks: "uuuuuuuuuuuuuuuuuuuuuuuu",
    state: "up",
    speed: "17s",
  },
  {
    location: "Branch 014",
    role: "Primary",
    isp: "Sample Broadband",
    latency: "86 ms",
    loss: "6%",
    checks: "uuuuuuuuwwuuuuuwwwuuuwww",
    state: "weak",
    speed: "21s",
  },
  {
    location: "Branch 022",
    role: "Primary",
    isp: "Demo Net",
    latency: "No reply",
    loss: "100%",
    checks: "uuuuuuuuuuuuuuuuuudddddd",
    state: "down",
    speed: "15s",
  },
  {
    location: "Branch 022",
    role: "Backup",
    isp: "Sample Broadband",
    latency: "21 ms",
    loss: "0%",
    checks: "uuuuuuuuuuuuuuuuuuuuuuuu",
    state: "up",
    speed: "19s",
  },
  {
    location: "Warehouse",
    role: "Primary",
    isp: "Example Fibre",
    latency: "6 ms",
    loss: "0%",
    checks: "uuuuuuuuuuuuuuuuuuuuuuuu",
    state: "up",
    speed: "23s",
  },
  {
    location: "Data centre",
    role: "Primary",
    isp: "Demo Net",
    latency: "2 ms",
    loss: "0%",
    checks: "uuuuuuuuuuuuuuuuuuuuuuuu",
    state: "up",
    speed: "25s",
  },
];

const STATE_LOOK: Record<LinkState, { label: string; className: string }> = {
  up: { label: "Up", className: "bg-good-soft text-good" },
  weak: { label: "Weak", className: "bg-warn-soft text-warn" },
  down: { label: "Down", className: "bg-bad-soft text-bad site-blink" },
};

const COLUMNS = "grid grid-cols-[1.3fr_1fr_70px_60px_1.6fr_78px] gap-3";

/**
 * A picture of the live view of the operations portal, drawn with made-up
 * links, in which one link is down and a ticket is raised for it.
 */
export function LiveViewPreview() {
  return (
    <div
      role="img"
      aria-label="The live view of the operations portal, with sample data: 128 links up, 3 weak and 1 down, and a ticket raised for the link that is down"
      className="border-line bg-panel mx-auto mt-12 max-w-[70rem] overflow-hidden rounded-2xl border"
    >
      <div
        aria-hidden
        className="border-line bg-well flex items-center gap-2 border-b px-3.5 py-2.5"
      >
        {[0, 1, 2].map((dot) => (
          <span key={dot} className="bg-line size-2.5 rounded-full" />
        ))}
        <span className="font-code text-ink-muted ml-3 truncate text-xs">
          routedesk.example.com/operations/monitoring
        </span>
        <span className="text-ink-muted ml-auto text-xs">Sample data</span>
      </div>
      <div aria-hidden className="flex min-h-[27rem]">
        <div className="border-line flex w-[60px] shrink-0 flex-col items-center gap-2 border-r py-3.5">
          <span className="bg-brand size-8 rounded-[10px]" />
          <RailIcon icon={Folder} />
          <RailIcon icon={Activity} isOpen />
          <RailIcon icon={Ticket} />
          <RailIcon icon={Receipt} />
        </div>
        <div className="border-line hidden w-[180px] shrink-0 flex-col gap-0.5 border-r px-2.5 py-4 text-sm md:flex">
          <span className="text-ink-muted px-2.5 pb-2.5 text-xs font-semibold">
            Monitoring
          </span>
          <span className="bg-brand-soft text-brand-dark rounded-[10px] px-2.5 py-2 font-semibold">
            Live view
          </span>
          {["NOC wall", "Uptime report", "Alerts"].map((page) => (
            <span key={page} className="text-ink-soft px-2.5 py-2">
              {page}
            </span>
          ))}
        </div>
        <div className="relative flex min-w-0 flex-1 flex-col gap-3.5 px-5 py-4">
          <div className="flex flex-wrap items-center justify-between gap-2.5">
            <strong className="text-xl">Live view</strong>
            <span className="text-ink-muted flex items-center gap-2 text-xs">
              <span className="bg-good-mark site-blink size-2 rounded-full" />
              Refreshes every 30 seconds
            </span>
          </div>
          <div className="bg-well flex flex-wrap gap-1 self-start rounded-xl p-1 text-sm font-semibold">
            <span className="bg-panel rounded-[9px] px-3.5 py-2">All 132</span>
            <span className="text-good px-3.5 py-2">Up 128</span>
            <span className="text-warn px-3.5 py-2">Weak 3</span>
            <span className="text-bad px-3.5 py-2">Down 1</span>
          </div>
          <div className="border-line overflow-x-auto rounded-xl border">
            <div className="min-w-[40rem]">
              <div
                className={classNames(
                  COLUMNS,
                  "border-line text-ink-muted border-b px-3.5 py-2.5 text-xs font-semibold",
                )}
              >
                <span>Location</span>
                <span>ISP</span>
                <span>Latency</span>
                <span>Loss</span>
                <span>Last checks</span>
                <span>State</span>
              </div>
              {SAMPLE_LINKS.map((link) => (
                <SampleRow key={`${link.location}-${link.role}`} link={link} />
              ))}
            </div>
          </div>
          <div className="site-toast border-line bg-panel absolute right-5 bottom-4 flex max-w-80 items-start gap-3 rounded-[14px] border px-4 py-3.5 text-sm shadow-[0_12px_32px_-16px_rgb(0_0_0/0.35)]">
            <span className="bg-bad-mark mt-1.5 size-2.5 shrink-0 rounded-full" />
            <span>
              <strong>Ticket TKT-1042 raised</strong>
              <br />
              <span className="text-ink-soft">
                Branch 022 is down. The Network team was told.
              </span>
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}

function RailIcon({
  icon: Icon,
  isOpen = false,
}: {
  icon: typeof Activity;
  isOpen?: boolean;
}) {
  return (
    <span
      className={classNames(
        "grid size-10 place-items-center rounded-xl",
        isOpen ? "bg-brand-soft text-brand-dark" : "text-ink-muted",
      )}
    >
      <Icon size={18} />
    </span>
  );
}

function SampleRow({ link }: { link: SampleLink }) {
  const look = STATE_LOOK[link.state];
  return (
    <div
      className={classNames(
        COLUMNS,
        "border-line items-center border-b px-3.5 py-2.5 text-sm last:border-b-0",
        link.state === "down" && "bg-bad-soft/50",
      )}
    >
      <span className="min-w-0">
        <strong className="block truncate">{link.location}</strong>
        <span className="text-ink-muted text-xs">{link.role}</span>
      </span>
      <span className="text-ink-soft truncate">{link.isp}</span>
      <span className="font-code text-[13px]">{link.latency}</span>
      <span className="font-code text-[13px]">{link.loss}</span>
      <BeatStrip pattern={link.checks} speed={link.speed} />
      <span
        className={classNames(
          "justify-self-start rounded-full px-2.5 py-0.5 text-xs font-semibold",
          look.className,
        )}
      >
        {look.label}
      </span>
    </div>
  );
}
