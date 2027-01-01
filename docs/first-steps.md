# First steps

What to set up after you have logged in for the first time.

## Send your first invoice

1. Under **Settings > Company**, add your company with its state and GST number. Without a GST number, invoices have no tax.
2. On the project, add a billing profile with the customer's address. Fill in the state of each location, because it decides between CGST + SGST and IGST.
3. On a link, add what the customer pays. **Upcoming invoices** on the project shows what will be invoiced and says if something is missing.
4. The API creates drafts at start-up and then every hour. Open one under **Invoices** and issue it. To skip this step for a customer, tick "Issue invoices without asking" on the billing profile.

The tax settings that come with RouteDesk are a starting point, not advice. Let your accountant confirm the rates, the service codes and the state rule before the first real invoice.

## Monitor your first link

1. Fill in the static IPv4 address of a link, and move the link to **Live**. Nothing else is needed.
2. Keep the monitoring program running. Within a minute the link shows up under **Live view** in the menu.
3. If it stays "Down" although it works, its router probably does not answer pings. Allow them there, or enter another address under **Uptime and pings > Settings** on the link, such as the gateway.
4. Under **Settings > Alert rules**, choose who is told when a link is down. To begin with, staff are told on screen only.
