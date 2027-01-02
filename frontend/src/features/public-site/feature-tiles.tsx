import { FeatureTile } from "./feature-tile";
import { InvoicePreview } from "./invoice-preview";
import { MonitoringPreview } from "./monitoring-preview";
import { NocWallPreview } from "./noc-wall-preview";
import { SearchPreview } from "./search-preview";
import { SectionHeading } from "./section-heading";
import { SiteMapPreview } from "./site-map-preview";
import { TicketBoardPreview } from "./ticket-board-preview";

/** The main features, each with a small moving picture. */
export function FeatureTiles() {
  return (
    <section
      id="features"
      className="border-line bg-panel scroll-mt-24 border-y"
    >
      <div className="mx-auto max-w-[70rem] px-6 py-20">
        <SectionHeading
          label="Features"
          title="Everything a managed internet team needs"
          text="For companies that order, install and look after internet links from several ISPs for their customers."
        />
        <div className="grid grid-cols-[repeat(auto-fit,minmax(20rem,1fr))] gap-4">
          <FeatureTile
            title="Live monitoring"
            text="The static IP of every live link is pinged once a minute. See what is up, weak or down, with uptime, latency and packet loss for up to a year."
            preview={<MonitoringPreview />}
          />
          <FeatureTile
            title="Tickets and teams"
            text="A board and list with your own statuses and fields. A new connection moves from team to team until it is live, with time targets in working hours."
            preview={<TicketBoardPreview />}
          />
          <FeatureTile
            title="NOC wall"
            text="One board of links that are down or weak across all projects, for the screen in the network team's room, with ping and ticket buttons."
            preview={<NocWallPreview />}
          />
          <FeatureTile
            title="Billing and ISP payments"
            text="Invoices with GST, PDF download, credit notes and payments. What each ISP is owed and when, worked out from the costs on each link."
            preview={<InvoicePreview />}
          />
          <FeatureTile
            title="A portal for your customers"
            text="A map of their sites, which links are down, the best and worst of the last 30 days, their invoices and tickets. Only their own sites."
            preview={<SiteMapPreview />}
          />
          <FeatureTile
            title="One search for everything"
            text="Names, codes, phone numbers, IP addresses, serial numbers, ticket messages and invoices. Everyone finds only what they may open."
            preview={<SearchPreview />}
          />
        </div>
      </div>
    </section>
  );
}
