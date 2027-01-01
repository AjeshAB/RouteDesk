# Working in this repository

These rules apply to everyone who changes code here, people and AI agents alike. Read [docs/architecture.md](docs/architecture.md) first.

## Structure

- **One thing per file.** One endpoint, one use case, one component or one group of closely related helpers. No catch-all files such as `utils` or `helpers`.
- **Features have the same name in every layer.** Users live in `domain/src/users`, `db/src/users.rs`, `services/src/users`, `api/src/routes/users` and `frontend/src/features/users`.
- **Backend requests pass through fixed layers:** route, service, repository.
  - `api` routes read the request, call one service and shape the answer. No rules, no permission checks.
  - `services` check permission first, apply the rules and own the transaction. No SQL, no HTTP.
  - `db` holds all SQL. No rules.
  - `domain` holds the rules as plain code, without SQL or HTTP.
  - `documents` draws PDF files and spreadsheets from records that a service loaded, and reads spreadsheets.
- **Frontend pages in `src/app` only put components together.** Logic goes in `src/features/<feature>`, and parts used by several features in `src/components/ui`.
- **The core stands alone.** Everything outside `enterprise` is free under the MIT License and must build, run and pass its tests without that folder. Only paid features go in there. Never move a feature out of the core unless the owner of the project asks for it.
- **Reuse before adding.** Look in `domain/src/shared`, `services/src/shared` and `components/ui` first. When something is needed a second time, move it to a shared place instead of copying it.

## Comments

- Every module, public function, type and component has a doc comment that says what it does and, where it is not obvious, why.
- Comments inside code explain reasons, not what the next line does.

## Security

- This repository is public, with its history. Use made-up data in code, tests, screenshots and pull requests.
- Every service that acts for a person takes an `Actor` and starts with `actor.require(...)`. Hiding a button is never the protection.
- Anyone handing out access must pass `require_can_grant`, so nobody can give away more than they have.
- Customer requests must be limited to that customer's own projects, in the service. Pass `actor.limited_to()` to the query, which then leaves out the rest.
- Never log, return or commit passwords, tokens or real customer data. `LogMailer` is the one deliberate exception, for development.
- Passwords of routers, Wi-Fi and portals are stored with `SecretBox` and read one at a time through `link_credentials::reveal_password`, which records who looked.
- Every change to a record writes to the change log in the same transaction.

## Common tasks

**Add a module or permission.** Add a file in `backend/crates/domain/src/access/catalogue/` and list it in `mod.rs`. The role editor picks it up by itself. When its pages exist, add them to `frontend/src/components/layout/navigation.ts`.

**Add a built-in detail** to a project, location, ISP, link or device. Add one line in `backend/crates/domain/src/fields/catalogue/`. The form, the page, the checks and the history pick it up. Mark it `.internal()` if customers must not see it. Never change the key of an existing one. What only one company needs is a custom field, added under Settings > Form fields without code.

**Add an alert.** Add the event with its conditions and wording in `backend/crates/domain/src/alerts/event.rs`, and its starting rule in a migration. If it follows from dates in the records, add a query to `db/src/alert_facts.rs`. New rules must not email customers by themselves.

**Make something searchable.** Optional details are searched by themselves. For another column, add it to the query of its record in `backend/crates/db/src/search`, and its name to `domain/src/search/fact_labels.rs`. Leave it out for customers if it is internal, and test that.

**Add a setting.** Read it in `backend/crates/common/src/config`, explain it in `backend/.env.example`, and pass it on in `self-host/compose.yml`.

**Describe a new feature.** Add a line to [docs/features.md](docs/features.md). The README names only the main ones.

**Change the database.** Add a new numbered file in `backend/migrations`. Never edit one that has been merged.

**Change a query.** Run `cargo sqlx prepare --workspace -- --all-targets` in `backend` and commit `.sqlx`.

**Change a tax rate.** Never in code. Rates are data under Settings. A new country needs rows in `countries` and `regions`, and tax categories.

**Work with money.** Use whole hundredths and the helpers in `domain/src/shared/money.rs`. Never use floating-point numbers. An issued invoice must never change: correct it with a credit note.

**Change an endpoint.** Run `npm run api:generate` in `frontend` and commit the result. Never edit `src/lib/api/generated` by hand.

## Checks

All of these must pass before a pull request is ready:

```sh
cd backend
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace          # needs PostgreSQL

cd frontend
npm run format:check
npm run lint
npm run typecheck
npm test
npm run build
```

Business rules need unit tests. Endpoints need tests in `backend/crates/api/tests` against a real database, including access by someone without the permission.

## Language

Text on screen is plain and short, in full sentences, with British spelling ("organisation"). Error messages say what happened and what to do next.
