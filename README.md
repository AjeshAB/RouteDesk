# RouteDesk

A platform for managing internet connections across many customer sites: live link monitoring, ticketing, billing and payments. One login opens one of two portals, depending on the person's role:

- **Customer portal**: customers see their own sites, links, payments and tickets.
- **Operations portal**: staff manage customers, links, monitoring, finance and users.

## What works today

- Login, logout, automatic session renewal, forgotten and changed passwords
- Users, with one or more roles each
- Teams, in which each person is a Lead or an Employee and gets the access that comes with it. Delivery Masters, Feasibility Challengers, Network Warriors and Sales Team exist from the start
- Tickets for new connections, faults, payments and other requests, about a link, location or project, each with a team, people, files and a timeline of notes, calls, visits and changes
- Ticket settings on screen: your own statuses, types, priorities and timeline entries, which status can follow which, and what must be filled in first
- A ticket board with drag and drop, and a list with groups. Both have filters on any field, sorting and their own columns. Views are saved for oneself, shared with all staff or pinned to the menu
- Changes to many tickets at once, tags, merging of repeated tickets and an Excel download
- A ticket for each new connection, which follows the link from team to team until it is live, and the tickets on every link, location and project page
- Customers raise tickets, answer, add files and see where they stand in their portal. Notes stay with staff
- Time targets for the first reply and for the whole work, by priority, type or project, in working hours with holidays. Lists show the time left, and the team is told before and after a miss
- Rules that change tickets by themselves, automatic sharing of new tickets within a team, saved replies, followers and mentions of colleagues
- A ticket for every link that monitoring finds down, one for each outage
- One search over everything, with Ctrl+K or Cmd+K: names, codes, phone numbers, IP addresses, serial numbers, ticket messages, invoices and your own fields. Everyone finds only what they can open
- Roles with any mix of permissions, chosen module by module, and role sets
- Projects, one for each customer, with contacts and billing profiles (GST numbers are checked)
- Locations under a project, and any number of ISP links at each: Primary, Secondary, Backup or roles of your own
- Everything about a link from the first request to its end: about 65 optional details, equipment, contacts and a stage that moves from request to live
- Wi-Fi, router and portal passwords, encrypted, with a record of everyone who looked at one
- ISPs with their support contacts, and a settings page for the lists that forms offer
- Prices and ISP costs on a link, location or project, with the margin per month: once, monthly, every 3 months, yearly or any other period, with discounts
- Invoices that are made on the day they are due, with GST, numbers without gaps, PDF download, credit notes and payments
- ISP payments: what each ISP has to be paid and when, worked out from the costs, with payments, payment proofs, ISP invoices, income tax held back, rejections and refunds
- Expenses of the office and one-off payments for locations, with receipts and sums
- A finance report with income, costs and margin by project, location, ISP or month, based on the due, payment, activation or commencement date, with an Excel download
- Tax rates, service codes and your own companies as settings, so another country needs no new code
- Importing locations and links from Excel, with a check that lists every mistake before anything is saved
- Form fields that can be hidden, required or added on screen, also from a stage of the installation on
- Alerts for late installations, ending contracts and warranties, unpaid invoices and ISP payments that are due, with rules for the company, a project, a location or a link
- Uptime monitoring: the static IP of every live link is pinged once a minute. A live view shows what is up, weak or down, and each link has its uptime, outages, latency, packet loss and jitter for up to a year, and a log of every single ping for 30 days
- Live monitoring and an uptime report by link, project, location or ISP, with filters for project, location, state, ISP, role and connection, and alerts for links and locations that are down or weak
- Files, such as installation photos, ISP invoices and contracts, on a project, location, link or ISP, each marked for customers, for staff or only for people who see costs
- A customer portal where customers see their own locations, links and invoices, without internal notes, costs or passwords
- Logged-in devices, which an administrator can log out from a distance
- A history of who changed what
- Light and dark mode, which follow the device or each person's own choice, and a menu that folds to its icons

Emails are not sent yet. They are written to the API's log, including password reset links. See [Connecting a mail server](backend/README.md#connecting-a-mail-server).

## Run it on your computer

You need [Rust](https://rustup.rs) 1.94 or newer, [Node.js](https://nodejs.org) 22.18 or newer, and Docker (or your own PostgreSQL 16).

```sh
# 1. Database
docker compose up -d

# 2. API, on http://localhost:8080
cd backend
cp .env.example .env
openssl rand -hex 32                # put the result after SECRETS_KEY= in .env
cargo run --bin create_admin -- you@example.com "Your Name"   # prints a temporary password
cargo run

# 3. Website, on http://localhost:3000 (in a second terminal)
cd frontend
npm install
npm run dev

# 4. Monitoring, which pings the links (in a third terminal)
cd backend
cargo run --bin worker
```

Open <http://localhost:3000> and log in with the temporary password. The API creates and updates the database tables by itself.

## Send your first invoice

1. Under **Settings**, add your company with its state and GST number. Without a GST number, invoices have no tax.
2. On the project, add a billing profile with the customer's address. Fill in the state of each location, because it decides between CGST + SGST and IGST.
3. On a link, add what the customer pays. **Upcoming invoices** on the project shows what will be invoiced and says if something is missing.
4. The API creates drafts at start-up and then every hour. Open one under **Invoices** and issue it. To skip this step for a customer, tick "Issue invoices without asking" on the billing profile.

The tax settings that come with RouteDesk are a starting point, not advice. Let your accountant confirm the rates, the service codes and the state rule before the first real invoice.

## Monitor your first link

1. Fill in the static IPv4 address of a link, and move the link to **Live**. Nothing else is needed.
2. Keep the monitoring program running. Within a minute the link shows up under **Live view** in the menu.
3. If it stays "Down" although it works, its router probably does not answer pings. Allow them there, or enter another address under **Uptime and pings > Settings** on the link, such as the gateway.
4. Under **Alerts**, choose who is told when a link is down. To begin with, staff are told on screen only.

## Where things are

| Path | What it holds |
| --- | --- |
| [`backend/`](backend/README.md) | API and monitoring program in Rust, and the database migrations |
| [`frontend/`](frontend/README.md) | Website in Next.js and TypeScript |
| [`docs/architecture.md`](docs/architecture.md) | How the parts fit together, login and permissions |
| [`docs/decisions.md`](docs/decisions.md) | Technical choices and their reasons |
| [`AGENTS.md`](AGENTS.md) | Rules for everyone who writes code here, people and AI agents |
| `.github/workflows/` | Checks that run on every pull request |

## Before going live

- Serve the site over HTTPS and set `COOKIE_SECURE=true`.
- Put a reverse proxy in front of the frontend, and do not expose the API or the frontend server directly. `TRUSTED_PROXY_HOPS` in [`backend/.env.example`](backend/.env.example) explains why.
- Give the live site its own `SECRETS_KEY`, and keep a copy somewhere safe, apart from the database backups. Without it the stored Wi-Fi and router passwords cannot be read again.
- Create a private bucket for uploaded files in Amazon S3 or any storage that works like it, and fill in the `FILES_*` settings. See [Keeping uploaded files](backend/README.md#keeping-uploaded-files). Back it up together with the database.
- Run the monitoring program on a server that is always on, and let it restart by itself. See [Monitoring links](backend/README.md#monitoring-links).
- Connect a mail server. Until then, anyone who can read the API's log can use the reset links in it.
