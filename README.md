<h1 align="center">RouteDesk</h1>

<p align="center">
  <strong>Open source software for managing internet connections across many customer sites.</strong><br>
  Monitoring, tickets, billing and a portal for your customers, in one place.
</p>

<p align="center">
  <a href="#screenshots">Screenshots</a> ·
  <a href="#host-routedesk">Host it</a> ·
  <a href="docs/features.md">Features</a> ·
  <a href="docs/architecture.md">Architecture</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/live-view-dark.png">
  <img alt="The live view: how many links are down, weak and up, and the latest checks of each link" src="docs/images/live-view-light.png">
</picture>

RouteDesk is for companies that order, install and look after internet links from several ISPs for their customers. Your staff work in the operations portal. Your customers log in to their own portal and see their sites, links, tickets and invoices, and nothing else.

## What it does

- **Live monitoring.** Every live link is pinged once a minute, and 10,000 links are checked in about 17 seconds. See what is up, weak or down, with uptime, outages, latency and packet loss for up to a year.
- **NOC wall.** One board of the links that are down or weak across all projects, made for a big screen. A small version opens beside any page, and a message appears when links go down.
- **Tickets.** A board and list with your own statuses, types and fields. A link that goes down gets a ticket by itself, and a new connection moves from team to team until it is live. Customers raise and answer tickets in their portal or by email. Time targets and rules keep work from being forgotten.
- **Projects, locations and links.** Everything about a connection, from the first request to its end, with an encrypted store for router and Wi-Fi passwords.
- **Billing.** Invoices with GST, PDF download, credit notes and payments. ISP payments with proofs and refunds, expenses, and reports of income, costs and margin. Tax rates are settings, so other countries need no new code.
- **Customer portal.** A dashboard with a map, where a link is down, the best and worst links, and a forecast for each link from its own past.
- **Alerts and email reports.** For links that are down, late installations, ending contracts and unpaid invoices, with rules for the company, a project, a location or a link. Reports go out every day, week or month.
- **Safe access.** Teams, and roles with any mix of permissions, chosen module by module. Two-step sign-in, a list of logged-in devices, a mail log and a history of who changed what.
- **Made to fit.** Your own form fields, import from Excel, one search that understands phrases such as "down links in Kochi", a public website with a contact form, and light and dark mode.

[All features](docs/features.md)

> [!NOTE]
> RouteDesk is young and has no numbered releases yet.

## Screenshots

Everything in these pictures is made-up data. Click one to enlarge it.

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/noc-wall.png"><img alt="The NOC wall with a card for each link that is down or weak" src="docs/images/noc-wall.png"></a><br>
      <strong>NOC wall.</strong> Down and weak links of every project on one board.
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/ticket-board.png"><img alt="The ticket board with a column for each status" src="docs/images/ticket-board.png"></a><br>
      <strong>Tickets.</strong> Drag them from status to status, or work in a list.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/link-uptime.png"><img alt="The uptime page of one link with its summary of the last 24 hours" src="docs/images/link-uptime.png"></a><br>
      <strong>Uptime of a link.</strong> Outages, latency and packet loss for up to a year.
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/location.png"><img alt="The page of a location with its primary and backup link" src="docs/images/location.png"></a><br>
      <strong>A location.</strong> Its ISP links with their live status and main details.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/customer-dashboard.png"><img alt="The dashboard of a customer with a map of their locations" src="docs/images/customer-dashboard.png"></a><br>
      <strong>Customer portal.</strong> What customers see when they log in.
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/finance-report.png"><img alt="The finance report with sums for each project" src="docs/images/finance-report.png"></a><br>
      <strong>Reports.</strong> Income, ISP costs and margin.
    </td>
  </tr>
</table>

## Host RouteDesk

RouteDesk runs in Docker on one server of your own. These five parts start together:

| Part | What it does |
| --- | --- |
| `proxy` | Receives visitors on ports 80 and 443 and gets the HTTPS certificate by itself |
| `web` | The website, for staff, customers and visitors |
| `api` | Logins, records, invoices and emails. It creates and updates the database tables by itself |
| `worker` | The monitoring program, which pings the links all day |
| `database` | PostgreSQL 16 |

### What you need

- A Linux server that is always on, with [Docker](https://docs.docker.com/engine/install/) and its Compose plugin. Building takes about 4 GB of memory and 10 GB of disk.
- A domain name that points to the server.
- Ports 80 and 443 open to the internet, and pings allowed from the server to the outside.

To try it on your own computer, you only need Docker. Keep `DOMAIN=localhost`, and continue when the browser warns about the certificate.

### Install

```sh
git clone https://github.com/AjeshAB/RouteDesk.git
cd RouteDesk/self-host
cp .env.example .env
openssl rand -hex 24      # put the result after POSTGRES_PASSWORD= in .env
openssl rand -hex 32      # put the result after SECRETS_KEY= in .env
```

Fill in `DOMAIN` in `.env` as well. Then start everything and create your login:

```sh
docker compose up -d --build
docker compose exec api create_admin you@example.com "Your Name"
```

The last command prints a temporary password. Open `https://` followed by your domain, and log in with it. [First steps](docs/first-steps.md) shows how to monitor a link and send an invoice.

### Look after it

Run these in `self-host`:

| Task | Command |
| --- | --- |
| See what is running | `docker compose ps` |
| Read the log of a part | `docker compose logs api`, or `worker`, `web`, `proxy`, `database` |
| Use changed settings in `.env` | `docker compose up -d` |
| Update, after a [backup](docs/self-hosting.md#back-up) | `git pull && docker compose up -d --build` |
| Stop everything and keep the data | `docker compose down` |

[The self-hosting guide](docs/self-hosting.md) explains backups, emails, file storage, the public website, using your own web server such as nginx, and common problems.

## Develop on your computer

You need [Rust](https://rustup.rs) 1.94 or newer, [Node.js](https://nodejs.org) 22.18 or newer, and Docker (or your own PostgreSQL 16).

```sh
# 1. Database
docker compose up -d

# 2. API, on http://localhost:8080
cd backend
cp .env.example .env
openssl rand -hex 32                # put the result after SECRETS_KEY= in .env
cargo run --bin create_admin -- you@example.com "Your Name"   # prints a temporary password
cargo run --bin seed_demo           # optional: made-up customers and a login for every role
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

With the demo data, you can also log in as `demo-admin@example.com` or `customer.kayal-retail@example.com` with the password `routedesk-demo-login`. Leave out step 4 then: the demo links have addresses that never answer, so monitoring would soon show them all as down. [More about the demo data](backend/README.md#demo-data)

## Where things are

| Path | What it holds |
| --- | --- |
| [`backend/`](backend/README.md) | API and monitoring program in Rust, and the database migrations |
| [`frontend/`](frontend/README.md) | Website in Next.js and TypeScript |
| [`self-host/`](docs/self-hosting.md) | Everything to run RouteDesk on a server with Docker |
| [`enterprise/`](enterprise/README.md) | Reserved for paid features. Empty today |
| [`docs/features.md`](docs/features.md) | Everything RouteDesk can do |
| [`docs/architecture.md`](docs/architecture.md) | How the parts fit together, login and permissions |
| [`docs/decisions.md`](docs/decisions.md) | Technical choices and their reasons |
| [`AGENTS.md`](AGENTS.md) | Rules for everyone who writes code here, people and AI agents |

## Before going live

The [self-hosting setup](docs/self-hosting.md) takes care of the first two points.

- Serve the site over HTTPS and set `COOKIE_SECURE=true`.
- Put a reverse proxy in front of the frontend, and do not expose the API or the frontend server directly. `TRUSTED_PROXY_HOPS` in [`backend/.env.example`](backend/.env.example) explains why.
- Give the live site its own `SECRETS_KEY`, and keep a copy somewhere safe, apart from the database backups. Without it the stored Wi-Fi and router passwords cannot be read again.
- Back up the uploaded files together with the database. A folder is enough for one server. With several, use a private bucket in Amazon S3 or any storage that works like it. See [Keeping uploaded files](backend/README.md#keeping-uploaded-files).
- Ask for two-step sign-in from roles with wide access, under People > Roles > Two-step sign-in.
- Run the monitoring program on a server that is always on, and let it restart by itself. With many links, set `MONITOR_PINGS_PER_SECOND` to what the server's connection and firewalls let through. See [Monitoring links](backend/README.md#monitoring-links).
- Fill in the `SITE_*` settings, and have a lawyer check the drafts of the terms and policies on the [public website](docs/self-hosting.md#the-public-website).
- [Connect a mail server](backend/README.md#connecting-a-mail-server). Until then, anyone who can read the API's log can use the reset links in it.

## Contribute

Bug reports, ideas and code are welcome. Start with the [contributor guide](CONTRIBUTING.md). Please report security problems [privately](SECURITY.md).

## Licence

RouteDesk is open core. The core, which today is all of RouteDesk, is free under the [MIT License](LICENSE). The [`enterprise`](enterprise/README.md) folder is reserved for paid features and has a [commercial licence](enterprise/LICENSE), which is still a draft.
