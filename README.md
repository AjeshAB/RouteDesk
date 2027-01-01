# RouteDesk

A platform for managing internet connections across many customer sites: live link monitoring, ticketing, billing and payments. One login opens one of two portals, depending on the person's role:

- **Customer portal**: customers see their own sites, links, payments and tickets.
- **Operations portal**: staff manage customers, links, monitoring, finance and users.

## What works today

- Login, logout, automatic session renewal, forgotten and changed passwords
- Users, with one or more roles each
- Roles with any mix of permissions, chosen module by module, and role sets
- Logged-in devices, which an administrator can log out from a distance
- A change log in the database for users, roles, role sets and revoked logins

Emails are not sent yet. They are written to the API's log, including password reset links. See [Connecting a mail server](backend/README.md#connecting-a-mail-server).

## Run it on your computer

You need [Rust](https://rustup.rs) 1.94 or newer, [Node.js](https://nodejs.org) 22.18 or newer, and Docker (or your own PostgreSQL 16).

```sh
# 1. Database
docker compose up -d

# 2. API, on http://localhost:8080
cd backend
cp .env.example .env
cargo run --bin create_admin -- you@example.com "Your Name"   # prints a temporary password
cargo run

# 3. Website, on http://localhost:3000 (in a second terminal)
cd frontend
npm install
npm run dev
```

Open <http://localhost:3000> and log in with the temporary password. The API creates and updates the database tables by itself.

## Where things are

| Path | What it holds |
| --- | --- |
| [`backend/`](backend/README.md) | API in Rust with Axum, and the database migrations |
| [`frontend/`](frontend/README.md) | Website in Next.js and TypeScript |
| [`docs/architecture.md`](docs/architecture.md) | How the parts fit together, login and permissions |
| [`docs/decisions.md`](docs/decisions.md) | Technical choices and their reasons |
| [`AGENTS.md`](AGENTS.md) | Rules for everyone who writes code here, people and AI agents |
| `.github/workflows/` | Checks that run on every pull request |

## Before going live

- Serve the site over HTTPS and set `COOKIE_SECURE=true`.
- Put a reverse proxy in front of the frontend, and do not expose the API or the frontend server directly. `TRUSTED_PROXY_HOPS` in [`backend/.env.example`](backend/.env.example) explains why.
- Connect a mail server. Until then, anyone who can read the API's log can use the reset links in it.
