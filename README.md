<h1 align="center">RouteDesk</h1>

<p align="center">
  <strong>Open source software for managing internet connections across many customer sites.</strong><br>
  Monitoring, tickets, billing and a portal for your customers, in one place.
</p>

<p align="center">
  <a href="docs/self-hosting.md">Self-host</a> ·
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
- **Tickets.** A board and list with your own statuses, types and fields. A new connection moves from team to team until it is live, and customers can raise and answer tickets, also by email. Time targets and rules keep work from being forgotten.
- **Projects, locations and links.** Everything about a connection, from the first request to its end, with an encrypted store for router and Wi-Fi passwords.
- **Billing.** Prices and ISP costs, and invoices with GST, PDF download, credit notes and payments. ISP payments with proofs and refunds, expenses, and reports of income, costs and margin. Tax rates are settings, so other countries need no new code.
- **Alerts.** For links that are down, late installations, ending contracts and unpaid invoices, with rules for the company, a project, a location or a link.
- **Flexible access.** Teams, and roles with any mix of permissions, chosen module by module.
- **Made to fit.** Your own form fields, import from Excel, one search over everything, light and dark mode.

[All features](docs/features.md)

> [!NOTE]
> RouteDesk is young and has no numbered releases yet.

## Self-host

You need a server with Docker and a domain name. To try it on your own computer, keep `DOMAIN=localhost`.

```sh
git clone https://github.com/AjeshAB/RouteDesk.git
cd RouteDesk/self-host
cp .env.example .env          # then fill in the first three settings
docker compose up -d --build
docker compose exec api create_admin you@example.com "Your Name"
```

The last command prints a temporary password. [The guide](docs/self-hosting.md) explains the settings, backups and updates. Afterwards, [first steps](docs/first-steps.md) shows how to monitor a link and send an invoice.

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
- Run the monitoring program on a server that is always on, and let it restart by itself. With many links, set `MONITOR_PINGS_PER_SECOND` to what the server's connection and firewalls let through. See [Monitoring links](backend/README.md#monitoring-links).
- [Connect a mail server](backend/README.md#connecting-a-mail-server). Until then, anyone who can read the API's log can use the reset links in it.

## Contribute

Bug reports, ideas and code are welcome. Start with the [contributor guide](CONTRIBUTING.md). Please report security problems [privately](SECURITY.md).

## Licence

RouteDesk is open core. The core, which today is all of RouteDesk, is free under the [MIT License](LICENSE). The [`enterprise`](enterprise/README.md) folder is reserved for paid features and has a [commercial licence](enterprise/LICENSE), which is still a draft.
