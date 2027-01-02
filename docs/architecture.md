# Architecture

```mermaid
flowchart LR
    Browser -->|pages and /api| Next[Frontend: Next.js]
    Next -->|/api passed on| API[API: Axum]
    API --> DB[(PostgreSQL)]
    Worker[Monitoring: worker] --> DB
    Worker -->|pings| Links[ISP links]
    API --> Bucket[(File storage)]
    API -->|sends emails| Mail[Mail server]
    API -->|reads emails about tickets| Mail
```

The browser only talks to the frontend server, which passes `/api` on to the backend. Everything is on one site, so the session cookie stays simple and no cross-site access has to be allowed.

## Backend

A Cargo workspace. Each crate may only use the ones below it:

| Crate | Job |
| --- | --- |
| `api` | HTTP: routes, cookies, error format, API description |
| `worker` | The monitoring program: pings links on a timer |
| `services` | Use cases: permission checks, rules, transactions |
| `documents` | PDF files, spreadsheets and the emails of reports, without outside services |
| `db` | SQL, one file per record type |
| `integrations` | Outside systems behind traits. Today: email, file storage and pings |
| `domain` | Rules and record types, without SQL or HTTP |
| `common` | Settings, password hashing, encryption, random secrets |

`api` and `worker` are two programs that use the same `services`. They share nothing but the database.

## Projects, locations and links

```mermaid
flowchart TD
    Project --> Location --> Link
    Project --> Billing[Billing profiles]
    Location -.->|invoices go to| Billing
    Link --> Equipment
    Link --> Logins[Logins and passwords]
    Link --> Stages[Stage history]
    ISP --> Link
    Customer[Customer login] -.->|sees| Project
```

- A **project** is one customer. A customer login is linked to one or more projects and sees nothing else. Staff see all of them.
- A **location** is a site. A **link** is one internet connection there, from one ISP.
- **Contacts** can belong to a project, a location, an ISP or a link.
- What a link is for (Primary, Secondary and so on) is a choice from an editable list. A role can be limited to one running link per location.

**Optional details.** Only names are required. Everything else, such as the installer's phone or the fibre box position, is described once in `domain/src/fields/catalogue` and stored as JSON next to the record. The frontend builds its forms from `GET /api/fields`. Internal details are removed before a customer gets a record.

**Stages.** A link moves from *requested* through *feasibility check*, *waiting for approval*, *installation* and *network check* to *live*. `domain/src/links/stage.rs` lists every step and the permission it needs, so the person who asks for a link is not the one who approves its order. A link that works already can start as live.

**Stored passwords.** Each is encrypted with AES-256-GCM, using the key in `SECRETS_KEY`, and tied to its own record so that it cannot be swapped with another. They live in a table of their own, never appear in lists or the history, and are sent only when someone with permission asks for one. That is recorded. Wi-Fi passwords have a separate permission, because more people need them.

**Fields without code.** Under Settings > Form fields, an administrator hides or requires a detail, or adds one. Hidden details keep their values. Custom ones are stored next to the others under `extra_<id>`. Code never reads the catalogue directly: `services/src/shared/fields.rs` loads `RecordFields`, which is the catalogue with these settings applied. A link cannot move on to a stage while a detail that is required there is missing.

**Import from Excel.** A project page offers a template with a column for every shown field, so own fields and new choices are in it by themselves. Each row is a location and one of its links. `domain/src/site_imports/plan.rs` turns the rows into records by the rules of the forms and lists every mistake. Both the preview and the import use it, and the import saves everything or nothing. The browser sends the file again to import it, so no file is kept. Passwords are left out on purpose: a spreadsheet is no place for them.

**Files.** A file belongs to a project, location, ISP, link, ISP payment or expense, and whoever may see or edit that record may see or edit its files. On top of that, each file is for customers, for staff, or only for people who see costs. The database holds the name and details, and a private S3-compatible bucket holds the content, under the file's id. `integrations/src/files` has the `FileStore` trait with a bucket, a folder for development and a memory store for tests. Content always passes through the API, which checks permission each time. `domain/src/files/format.rs` lists the accepted formats and compares the content with the name, so a web page cannot pose as a photo.

Storage cannot take part in a database transaction, so `file_removals` notes what has to go: each upload before it starts, and each file that was deleted, also together with its record. `api/src/file_timer.rs` removes that content every 10 minutes and tries again if the storage is away.

## Prices, tax and invoices

```mermaid
flowchart LR
    Charge[Prices] --> Plan[What is due]
    Profile[Billing profile: rules of the customer] --> Plan
    Seller[Our company] --> Plan
    Tax[Tax category and its rates] --> Plan
    Plan --> Draft --> Invoice[Issued invoice] --> Payments
    Invoice --> Credit[Credit notes]
```

- A **charge** belongs to a link, a location or a project. Its side says who pays: the customer pays us, or we pay the ISP. The two sides have separate permissions and separate histories. Customers see neither.
- Money is stored in whole hundredths (paise), rates in hundredths of a percent.
- `domain/src/invoices/plan.rs` works out what is due. It stores nothing, so the preview and the real run cannot differ. Repeating charges of a link run from the day it goes live to the day it is terminated.
- A **tax category** holds sets of rates. Each set starts on a day and has taxes for four situations: same state, same union territory, another state, and no tax (special economic zone or abroad). The names and rates are data.
- An invoice has one place of supply. Sites in two states give two invoices.
- The API runs the billing at start-up and every hour (`api/src/billing_timer.rs`). Running it more often, or in several copies, is harmless: each project is locked while it is billed, and the database refuses two lines for the same charge and day.
- Issuing copies names, addresses and rates into the invoice and takes the next number in the same transaction, so a failure leaves no gap. Numbers start again with each financial year.
- An issued invoice never changes. A credit note takes back all or part of it, and can release the periods to be invoiced again.
- Whether an invoice is paid or overdue is worked out when it is read, never stored.

## ISP payments, expenses and reports

- **What is due to an ISP is worked out, never stored.** `domain/src/isp_payments/cost.rs` goes through the charges on the ISP's side and leaves out the days that were settled. So a changed cost or a rejected payment shows at once. The list, the alerts and the report all use it.
- Before a link is live only its first period is due, because many ISPs want it in advance. Nothing is due after the link is terminated, or if it was not feasible.
- A **payment** has one line for each charge and period, so one bill can cover many links. Days and amounts can differ from what was expected, and the next period follows the days that were entered. The database refuses a second payment for the same charge and day.
- A payment is *paid*, *waived* (there was nothing to pay, with a reason) or *rejected*. A rejected one stays in the list and releases its days. It cannot be changed any more.
- A **refund** belongs to one line of a payment, and all refunds of a line together are never more than what was paid for it.
- **Expenses** of the office and of locations share a table and screens, but have separate permissions. Services take the permission from the kind of the expense.
- Files of payments and expenses are always for staff only, whatever the request says. `list_options.meaning` marks the file types for ISP invoices and payment proofs, so that they can be renamed.
- A **report** is a list of entries: invoice lines, credit notes, ISP payments, what is still due to ISPs, refunds and expenses. `domain/src/reports` chooses the day of each entry and adds them up before tax. The screen and the Excel file use the same entries.

## Tickets

- A **ticket** is a piece of work for a **team** and, within it, for any number of people. It can be about a link, a location or a project. The more exact place decides the others, so a ticket about a link always shows the right customer.
- **Statuses, types, priorities and timeline entries are data**, edited under Ticket settings. Each status belongs to one of three groups: *open*, *paused* or *resolved*. Code only asks for the group and never for a name, so that every status can be renamed.
- A **type** brings a default team and priority. It can limit which statuses are used, which can follow which, and which details are asked for. `domain/src/tickets/ticket_type.rs` holds the rule, and `next-statuses.ts` in the frontend mirrors it to offer the right buttons.
- A **status** can insist on a note or on details, such as the cause before a ticket is closed.
- **The timeline** joins two sources when it is read: `ticket_entries`, which people write, and the change log, which every service writes anyway. Only the author can correct an entry, and the change log keeps the old text.
- **Who can assign:** leads within their own team, Admins everywhere. Everyone else with `tickets.edit` can take a free ticket or step back from one. A ticket that moves to another team leaves behind the people who are not in it.
- **One query for everything.** List, board, groups and the Excel download all take a `TicketQuery`: search text, conditions and order. `domain/src/tickets/field.rs` lists the fields, including the company's own, and `query.rs` checks a query against them. To filter by something new, add it there and in `db/src/ticket_search.rs`, which is the only place that puts SQL together while the program runs. Values are always bound, never written into the text.
- **Groups** are tickets by the value of one field, with a total and the first few of each. The board and the grouped list both use them. A ticket for two people is in both their groups.
- **Views** are saved settings of the list or board. A view belongs to its maker until it is shared, which needs `tickets.share_views`. The open view and its unsaved changes are in the address, so "back" and links to colleagues work.
- **Changes to several tickets** go through the same services as a change to one, one ticket at a time. What could not be changed comes back with the reason.
- **A merged ticket** is closed and points to the one that goes on. Its notes and files move there.
- Changing the status names the status that the person saw. If a colleague was faster, the request is refused instead of undoing their change.
- **A ticket can follow a new link.** Ticket settings name the type for new connections and the team for each stage. `domain/src/tickets/link_follow.rs` decides what a step of the link means, and `services/src/tickets/follow_link.rs` passes the ticket on, closes it or opens it again, in the transaction of the step. The link keeps its own stages, and the timeline shows them with the alerts about the link.
- **Customers** see a ticket only if it is marked for them and belongs to one of their projects. They have endpoints (`/customer-tickets`) and record types of their own, in `domain/src/tickets/customer_ticket.rs`. What a ticket gains later therefore stays with staff until somebody adds it there. They never see team, priority, names of staff or internal notes. The staff endpoints refuse them with `actor.require_staff()`.
- **Replies** are timeline entries with `is_public`. `awaits_reply` says that the customer wrote last. A reply of the customer opens a closed ticket again for a number of days, which is a setting.
- **Every change of a ticket ends in `settle_ticket`.** It writes the change log, works out the clock again, tells the people concerned, lets the rules act and shares out a ticket without anybody. Whatever changes a ticket in a new way has to end there too.
- **The clock** counts working time in seconds. `tickets` stores what was worked before the last start and when that was, and from it the times at which a target is nearly missed and missed. A list therefore only compares dates and never needs the calendar. The clock stands still in a *paused* status. `domain/src/work_calendars/working_time.rs` adds and measures working time, and `closest_target` picks the target: the project's, then the type's, then the company's.
- **When a target, calendar or the warning share changes**, every open ticket is marked with `clock_is_stale` and worked out again, a few at once and the rest by the timer.
- **Rules** are a trigger, conditions in the form of a `TicketQuery`, and actions. They act in their order and once for each event. What a rule changes never starts another rule. An action that is not possible is taken back alone and explained in the timeline, so a rule can never stop a person's work.
- **The ticket timer** runs every minute: it works out stale clocks, raises and updates tickets for links that are down, and starts the rules that go by the time. `ticket_rule_runs` remembers what has been done. Copies of the API take turns with a database lock.
- **ISP payments that fall due get a ticket**, one for each link, location or project. `domain/src/tickets/payment_tickets.rs` decides, and `services/src/tickets/follow_isp_dues.rs` acts on the ticket timer. `ticket_isp_dues` remembers which payment is in which ticket. A later payment becomes a note in the open ticket. Once all are recorded, the ticket closes. It names no amounts, because people who see tickets may not see costs.
- **Messages about tickets are alerts** with a `ticket_id`. Being assigned, mentioned or a follower makes an alert for certain people, whom the rule can only add to. Customers cannot be chosen for any of them.

### Emails about tickets

```mermaid
flowchart LR
    Change[Change of a ticket] --> Outbox[ticket_emails] --> Mailer
    Inbox --> Log[received_emails] --> Ticket[New ticket or reply]
```

- `api/src/mail_timer.rs` sends and reads every 30 seconds, separately, so that a slow mailbox does not hold up answers.
- **Sending.** An email is stored in the transaction of the change that it is about. Each address gets its own, so nobody sees the others. The four kinds (`domain/src/ticket_emails/event.rs`) are off until an administrator switches them on.
- **Receiving.** `Inbox` in `integrations/src/mail` only reads. `mailboxes` remembers the last email that was seen, and `received_emails` what became of each, so none is handled twice.
- **Which ticket?** The email that it answers decides, or else the number in the subject. Anybody can write a number, so the sender must also belong to the ticket, and must either answer one of our emails or pass the mail host's check (DMARC). Everyone else gets a ticket of their own, with a note that names the ticket it is about, so staff can merge it. An email whose sender fails that check counts as one from a stranger.
- An email from a colleague becomes an internal note only if it answers one of our emails and passes the mail host's check. Only the topmost `Authentication-Results` counts, so the mailbox's provider has to add one. Holiday notices and newsletters are left alone, and so is our own address, so that two programs never answer each other without end.

## Monitoring

```mermaid
flowchart LR
    Worker -->|10 pings a minute| Link
    Worker --> Checks[link_checks: every ping, 30 days]
    Worker --> Slots[link_check_slots: half hours, for good]
    Worker --> Periods[link_status_periods: up, weak, down]
    Worker --> State[link_monitors: status now]
    State --> Alerts
```

- A link is checked if it is live, has an address and is not switched off. The address is its first static IPv4 address, or another one that someone entered. The view `link_monitoring` decides this in one place.
- A **check** is 10 pings, half a second apart. It is *failed* if nothing came back, *bad* if it was too slow or lost too much, and otherwise *good*. `domain/src/monitoring/state.rs` turns checks into a status.
- A link is **down** after several failed checks in a row, counted from the first of them. One answer ends it. **Weak** needs several bad checks, and as many good ones to end, so that the status does not flicker.
- How many checks and which limits comes from the closest alert rules. Where those set no limit, what the ISP promised on the link counts.
- **Uptime** is the time not down, divided by the time that was monitored. Time in which nobody checked, such as after the worker stopped, counts for neither side. So does a check in which the server itself was offline.
- Figures over a day come from the single checks, and longer ones from the half hours. They are half hours because Indian time is not a whole number of hours from UTC.
- `api` opens and closes alerts from the status, with the timer that handles all other alerts.
- The live view, the counts, the reports and the totals by project, location or ISP all choose their links with the SQL function `find_monitored_links`, and add up checks with `link_figures`. A new filter is added there once. The uptime of a project is the average of its links.
- Customers see the figures of their own links. Like everywhere, the service passes `actor.limited_to()` to the query.

## NOC wall

- One endpoint, `/noc-wall`, lists the links that are down or weak across all projects, down ones first, with the counts above the board. It is for staff with `noc_wall.view` only, because it covers every customer. It chooses links with `find_monitored_links` like the live view, so a new filter works on both.
- A down link is **on backup** if another link at its location is up or weak, and otherwise its site is **cut off**. `domain/src/noc_wall/wall.rs` counts the sites from the links on the board.
- Each link brings its open ticket: the one about the outage that is going on first, then the newest. People without `tickets.view` get none, and the board offers to raise one only to people with `tickets.create`.
- The board lists at most 500 links and says when there are more. The counts above it always cover all of them.
- **Saved filters** work like views of tickets. One belongs to its maker until it is shared, which needs `noc_wall.share_filters`. Leads of teams that see the wall get that from the start.
- The page asks for news every 15 seconds, also while it is not the window in focus, and can fill the screen with the browser's full screen mode.

## Customer dashboard

- Two endpoints feed it, because they differ in cost. `/dashboard` has the sites and links as they are now and is asked every 10 seconds. `/dashboard/performance` adds up a month and is asked every 5 minutes. Both are for customers only, and take the customer's id to every query.
- A **site** is down only if none of its links works. With one down and another one working it is weak, and the page says "On backup".
- **Quality** is the share of the monitored time in which a link was neither down nor weak. Best and worst are ranked by it, then by lost pings and latency (`domain/src/dashboard/ranking.rs`).
- The **forecast** compares the last 7 days of a link with the 21 days before. `domain/src/dashboard/outlook.rs` holds the limits. These are plain rules and no AI service, so nothing leaves the server and the page can say why a link is named.
- **The map** is drawn from two files in `frontend/public/map`, so no map service learns where customers are. A site without a position is put in the middle of its city, if that is one of the 7,000 in the file. `frontend/scripts/map/build-map.sh` makes the files from Natural Earth. They show borders as India sees them.
- `/demo` shows the same components with data from `frontend/src/features/demo`. It never asks the API for anything.

## Search

- `GET /api/search` looks through every kind of record at once. A match has every word that was typed, in any of its facts, so "jio kochi" finds the Jio link in Kochi.
- `domain/src/search/kind.rs` lists the kinds. Each has one query in `db/src/search`, which names its page, its project and its facts. `found_query.rs` adds the rest to all of them: the words, the order and who may see what.
- People find what they can open. A kind is skipped if its page is closed to them, and something without a page of its own, such as a contact, follows the page of its owner. Customers are limited to their own projects, and what is internal is not even searched, because a match alone would give it away.
- Optional details are searched if they are shown, including a company's own fields. Passwords and the content of files are never searched.
- A result says which fact matched if its name does not show it (`domain/src/search/hit.rs`).

## Login and sessions

1. The login endpoint checks the password (Argon2id) and creates a session with a random 256-bit secret.
2. The browser keeps the secret in a cookie that scripts cannot read. The database keeps only its hash.
3. Every request looks up the session, the account and the roles. That costs a few small queries, and means that revoking a device, deactivating a user or changing a role works from the very next request.
4. Using a session renews it. It ends after 24 hours without use or 30 days in total. Both limits are settings.

Other protections:

- Five failed logins for one email from one address pause that combination for 15 minutes. Higher limits apply per email and per address, but not to a browser that gave that account's right password before: it keeps a sealed mark in a cookie for 180 days, so strangers guessing from everywhere cannot lock the person out of their own devices.
- The public demo password is refused unless `APP_ORIGIN` is this computer.
- Login and "forgot password" answer the same way whether or not an account exists.
- Reset links work once, for 30 minutes, at most three per hour and account.
- Changing a password logs out the other devices. Resetting it logs out all of them.
- Requests that change data are refused if they come from another website.

New users and users whose password an administrator resets get a temporary password. Until they replace it, the API refuses everything else.

### Two-step sign-in

- People can add a code from an authenticator app (TOTP: SHA-1, six digits, 30 seconds, which every common app understands). `common/src/security/authenticator_key.rs` works out the codes with the `totp-rs` crate.
- Setting up creates a secret, shows it as a QR code and as letters, and changes nothing until a first code from the app proves that the app has it. The secret is encrypted like stored passwords, tied to its owner.
- With it on, a correct password does not start a session. It starts a *login challenge*, whose secret sits in a cookie of its own for 10 minutes. `POST /api/auth/login/code` then takes the code and starts the session.
- A code is accepted for its own 30 seconds and one step either side, and only once: `last_used_step` refuses it a second time.
- Ten backup codes of 12 characters each stand in for the app once each. Only their SHA-256, mixed with the owner's id, is stored.
- Five wrong codes in 15 minutes stop further codes for that person, however many logins are started.
- Turning it off or getting new backup codes needs the password and a code. Turning it on logs out the other devices.
- A role can require it. Its people are then refused everything but the setup, as with a temporary password, until they have set it up. It cannot be turned off while a role requires it.
- An administrator with `users.reset_two_factor` can remove it, such as after a lost phone. That logs the person out everywhere.

## Roles and permissions

- A **module** is an area of the product, such as Tickets. It has **actions**, such as view, edit and assign. Each action is a permission with a key like `tickets.assign`.
- The list of modules lives in code, in `domain/src/access/catalogue`, because a permission only means something where code checks it.
- A **role** is any selection of permissions, stored in the database. It belongs to one portal. A user can have several roles of the same portal and may do everything that any of them allows.
- A **team** gives one role to its leads and another to its employees, for as long as they are in it. The view `user_access_roles` joins these with the roles that a user holds directly (`user_roles`). Whatever decides about access reads the view.
- A **role set** is a named bundle of roles. Applying it copies its roles to the user, so changing the set later does not change people.

The database starts with one role per line of the product's role table. They are ordinary roles that can be changed or deleted, except **Admin**, which always has every permission, including those of modules added later.

Rules that keep this safe:

- People can only give out, change or remove access that they have themselves. The same goes for managing users: someone with fewer permissions cannot reset an Admin's password.
- Only an Admin can manage Admins, and the last active Admin cannot be removed.
- The same goes for teams: whoever adds someone, or changes what a team gives, must have that access. A team cannot give Admin.
- Everyone in the operations portal keeps at least one role. Leaving a team, or taking its role away, is refused if a person would have none.
- Nobody can change their own roles or teams, or deactivate themselves.
- Permissions for modules that are not built yet can already be given. They take effect when the module arrives.

## Alerts

```mermaid
flowchart LR
    Dates[Dates in the records] --> Run[Timer, every minute]
    Rules[Closest rule] --> Run
    Run --> Alert
    Alert --> Screen[Alerts page]
    Alert --> Emails[alert_emails] --> Mailer
```

- `domain/src/alerts/event.rs` lists what can happen. Each event has a rule of the company. A project, location or link can have its own, which replaces it as a whole.
- `services/src/alerts/run_alerts.rs` compares dates with the rules, opens what is new, closes what is no longer true, and decides with `next_step` whether to tell people, remind them or wait for the time window. An alert has a key, so running this again does not repeat it.
- Emails are first stored together with the alert and then sent, so none is lost while the mail server is away. After a failure the wait doubles each time.
- Alerts about live links come from their monitoring status instead of a date (`domain/src/alerts/live_alerts.rs`). The rest of the way is the same.
- Customers are reached through the contacts of their own project, never through a role, because a role would reach all customers.

## Email reports

An alert is about one record. A report is a list, and goes out at a fixed time.

```mermaid
flowchart LR
    Schedule[email_reports] --> Write[Timer, every minute]
    Records --> Write
    Write --> Run[email_report_runs] --> Emails[email_report_emails] --> Mailer
```

- `domain/src/email_reports/kind.rs` lists what there is. Each kind has a file there that turns records into `ReportContent`, and `documents/src/email_report.rs` writes that as HTML and plain text. To add a kind, add both there and load its records in `services/src/email_reports/build_report.rs`.
- `schedule.rs` works out the times by the clock of the company. `handled_until` remembers how far a report got, so copies of the API and restarts never send it twice. After a break it goes out once, not once for each missed day.
- Each address gets its own email, and a failed one is tried again like those of alerts. What was written is deleted after 30 days.
- Setting up or previewing a report needs the permission for what is in it, besides the one for alert rules. Otherwise somebody could have figures sent to them that they cannot open.
