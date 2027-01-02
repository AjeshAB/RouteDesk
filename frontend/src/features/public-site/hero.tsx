import Link from "next/link";

import { LiveViewPreview } from "./live-view-preview";

/** The top of the landing page: what RouteDesk does, and the live view. */
export function Hero() {
  return (
    <section className="px-6 pt-16 pb-12">
      <div className="mx-auto flex max-w-[70rem] flex-wrap items-end justify-between gap-8">
        <div className="flex min-w-0 flex-[1_1_35rem] flex-col gap-5">
          <span className="font-code text-ink-muted text-[13px]">
            RouteDesk / managed internet service portal
          </span>
          <h1 className="text-[42px] leading-[1.04] font-semibold tracking-[-0.03em] lg:text-[64px]">
            Know which branch is offline before the customer calls.
          </h1>
          <p className="text-ink-soft max-w-[39rem] text-[19px]">
            RouteDesk pings every leased line and broadband link once a minute,
            raises a ticket for the right team when one goes down, and keeps
            installations, ISP payments and GST invoices in one place.
          </p>
        </div>
        <div className="flex flex-col gap-3 pb-1.5">
          <div className="flex flex-wrap gap-3">
            <Link
              href="/contact"
              className="bg-brand text-on-brand hover:bg-brand-dark rounded-xl px-6 py-3.5 font-semibold"
            >
              Talk to us
            </Link>
            <Link
              href="/demo"
              className="border-line-strong bg-panel text-ink hover:bg-well rounded-xl border px-6 py-3.5 font-semibold"
            >
              See the live demo
            </Link>
          </div>
          <span className="text-ink-muted text-sm">
            Open source under MIT. Host it on your own server.
          </span>
        </div>
      </div>
      <LiveViewPreview />
    </section>
  );
}
