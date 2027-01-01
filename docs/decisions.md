# Decisions

Choices that are not obvious from the code, with their reasons. Add new ones at the end.

**Sessions in the database, not JWTs.** Administrators must be able to log out any device at once. A self-contained token stays valid until it expires, unless it is checked against a list on every request, which is a database lookup again.

**Permissions in code, roles in the database.** A permission does nothing unless code checks it, so inventing one on screen would be misleading. Everything that combines permissions is data and fully editable.

**A `services` crate between the API and the database.** The first plan put services inside `domain`. Keeping them apart leaves `domain` free of database code, and lets the monitoring worker reuse the services.

**SQL checked while compiling.** SQLx compares every query with the real tables. The results are stored in `backend/.sqlx`, so building needs no database.

**API client generated with `@hey-api/openapi-ts`.** A changed field shows up as a build error in the frontend. The better known `openapi-typescript` was marked as in maintenance mode in December 2026. The version is pinned because the package is still below 1.0.

**ESLint 9 and TypeScript 5.9.** The lint rules that Next.js brings along support ESLint up to 9 (`eslint-plugin-react`) and TypeScript up to 6.0 (`typescript-eslint`). Move up when they do.

**Password length instead of forced symbols.** At least 12 characters and no other pattern rules. Forced symbols lead to predictable passwords.

**Optional details as JSON, described in code.** A link has about 65 details that nobody has to fill in, and the list will keep growing. A column for each would need a migration, a query, an API field and an input every time. Anything that is searched, sorted, counted or calculated with is still a real column.

**Input types of the domain are the request bodies.** For projects and everything below them, `LocationInput` and its like are read directly from the request, and the service calls `.checked()`. A second, equal type in `api` would only be copied. Responses follow the same rule, because the records hold no secrets.

**Passwords for routers are encrypted, not hashed.** People have to read them again. The key is in the settings and not in the database, so a stolen backup is not enough. Each row notes which key was used, so that keys can be changed later.

**Countries, states and tax numbers are data.** India is filled in. Another country is a few rows, not new code.

**Invoices are made by the API itself, on a timer.** The work is small and safe to repeat, so a separate program or a queue would only be one more thing to run. It can move to the monitoring worker later, because it is an ordinary service.

**Drafts wait for approval by default.** An invoice cannot be changed once it has a number. A customer can be switched to automatic when the prices have proved right.

**PDFs are drawn in Rust with `krilla`.** The alternative was printing a web page with a headless browser, which needs several hundred megabytes and a second program on the server. Noto Sans is inside the program because the standard PDF fonts have no rupee sign. It covers Latin, Greek and Cyrillic letters. Names in Malayalam or Hindi need another font.

**No invoice without a state.** If the state of a site is missing, the project shows what to fill in. Guessing would put the wrong tax on a legal document.

**Ending a link does not change invoices that exist.** If it was paid in advance, someone decides whether to give money back, and writes a credit note.

**The closest alert rule counts as a whole.** Mixing single settings from the company, the project and the link would make it hard to see who is really told. A record either follows the rule above it or has a complete one of its own.

**New alert rules tell only staff, on screen.** Customers get emails only after someone chooses them as recipients. Nobody should email customers by surprise after an update.

**Custom fields cannot hold passwords.** They would be stored and shown in plain text. Passwords belong to a link's logins, which are encrypted.

**Custom fields are hidden, not deleted.** What was filled in stays readable in the history and comes back when the field is shown again.

**An import saves everything or nothing.** With half a file saved, someone would have to find out which half before trying again. A file holds at most 500 rows, so that saving it fits well within one request.

**One row per link in the import.** Two sheets, one for locations and one for links, would be tidier as data but harder to fill in. People have such lists with one row per line already.

**Files pass through the API, not straight between browser and bucket.** Direct links would save some traffic, but work for anyone who gets hold of one. This way permission is checked every time, and the bucket needs no public access and no cross-site settings. Files are limited to 20 MB, so the detour costs little.

**Only formats that cannot run anything.** Pictures, PDF, Word, Excel, CSV and plain text. Web pages, SVG pictures and Office files with macros are refused, because someone else will open them.

**ISP invoices are files for people who see costs.** Otherwise an uploaded invoice would show what the cost permission hides.

**Files have a list of types instead of a field for each.** One link has many photos and a new invoice every month, which a form field for one file could not hold. The types are an editable list.

**Teams give roles, they have no permissions of their own.** A second place for permissions would make it hard to see what a person may do. A role that comes from a team is looked up, not copied, so leaving the team takes it away at once. That is the difference to a role set.

**Teams are switched off, not deleted.** Tickets will name the team that worked on them.

**Statuses of tickets are data, their groups are code.** People can name and add statuses as they like. Rules such as "is this ticket done?" need something that stays the same, so they look at the group.

**Ticket settings are switched off, not deleted.** Old tickets keep the status, type and priority they had.

**The ticket timeline is put together when it is read.** Copying each change into a second table would risk two versions of the same story. The change log is written in the same transaction as the change, so nothing is missing.

**The mailbox is read, never changed.** People may keep working in it with their own mail program. RouteDesk remembers what it has seen in its own database instead of marking emails as read.

**A ticket number in an email is not proof.** Numbers are easy to guess. Only people who belong to the ticket can write in it by email.

**A ticket keeps its number when the prefix changes.** People have it in emails and on paper.

**Employees take tickets, leads hand them out.** Nobody gets work from a colleague without their lead knowing, and a free ticket does not have to wait for a lead.

**Monitoring is a program of its own.** Links must be checked while the API is updated or restarted. It also needs the permission to ping, and no keys.

**Pings are sent by our code, not by the `ping` command.** Starting a process for each link every minute would be slow, and its output differs between systems. `surge-ping` needs no administrator rights on most Linux systems.

**Ten pings a minute.** One ping cannot tell a lost packet from an outage, and gives no jitter. Ten show a loss of 10% at once and take five seconds.

**Status changes are stored, not worked out later.** An outage then stays what it was when people were told about it, even if the limits change afterwards.

**Single pings are kept for 30 days, half hours for good.** A hundred links make over four million checks a month. The half hours are enough for every chart and for uptime over years.

**Charts are drawn by a small component of our own.** They need a line, a band and columns over time. A chart library would be many times larger than the page around it.

**Ticket filters are the one query that is put together at run time.** Everything else is checked by SQLx when it compiles. With any field, comparison and order, that would take thousands of fixed queries. So one file builds the text from a fixed list of fields, and has tests for each kind of field.

**Searching tickets is a POST.** A set of filters is a small document. In an address it would be hard to read, and limited in length.

**The browser sends its distance to UTC with a search.** "Today" and "the last 7 days" mean the days of the person who looks, not those of the server.

**Changing many tickets is not all or nothing.** Unlike an import, each ticket stands for itself. Forty of them should not wait for one that lacks a cause.

**Closed tickets leave the board after 14 days.** Otherwise the last column would grow for ever. The list still has them.

**Cards have a "Move to" list besides dragging.** It works with a keyboard, a screen reader and on a phone, where dragging across columns is hard.

**The link leads, its ticket follows.** Both could say how far an installation is, and would soon disagree. So the stage is kept on the link alone, and people can take the step from either page.

**A second open ticket for a link is a warning, not an error.** A slow link can also have a billing question.

**Customers get records of their own instead of trimmed staff records.** Forgetting to add a field there is a gap that somebody notices. Forgetting to remove one would be a leak that nobody notices.

**Old tickets stay hidden from customers.** They were written when nobody but staff could read them. Staff can show them one by one.

**When a ticket changes to another customer, its replies and files become internal.** They were meant for the first customer.

**Time targets store dates, not only durations.** "Late" has to be a filter and an order for thousands of tickets. Counting working hours for each row on every look would be slow, and the same sum would be needed in SQL and in Rust.

**Rules cannot start each other.** Two rules that answer each other would go on for ever, and nobody could tell why a ticket changed. One event, one pass through the list, each step in the timeline with the name of its rule.

**A reply from a rule does not count as the first reply.** The target is about a person who has looked at the problem. An automatic "thank you" would make every target look met.

**Silence is counted in plain hours.** "Nobody wrote for a day" is easier to understand than nine working hours, and a rule can add a condition if nights should not count.

**An outage gets one ticket.** While a ticket for the link is open, a new outage is written in it. A ticket that was closed while the link was still down does not come back until the next outage.

**Timeline entries start as internal.** A note that goes to the customer by mistake does more harm than a reply that has to be sent again.

**The search reads the records themselves, without an index of its own.** A second copy would have to follow every change, and would be one more place that must know who may see what. With 24,000 links and 120,000 ticket messages, a search takes about half a second, and up to one and a half for a long number. If that becomes too slow, PostgreSQL's `pg_trgm` index comes before a separate search server.

**There is no permission to search.** It would only hide what the lists show anyway. The permissions of the records decide.

**Light and dark colours side by side, with CSS `light-dark()`.** Each colour name holds both values in one line of `globals.css`, so neither can be forgotten and components need no `dark:` classes. The build rewrites it for browsers that do not know it yet.

**Screen preferences in cookies, not in the browser's storage.** The server reads a cookie before it draws the page, so a dark page never flashes white first. Nothing has to be stored with the account.

**Blue for neutral states, although the product is emerald.** "Planned" in emerald would look the same as "Active" in green.

**ISP payments start from a list of what is due.** Typing in each payment from nothing would leave gaps that nobody sees. Ticking what was paid keeps the days complete, and what is missing stays on the list as late.

**A rejected payment is final.** Bringing it back could pay for days that another payment covers by now. Recording it again checks that.

**"Nothing to pay" is a record of its own.** Free months, and months that were paid before RouteDesk was used, have to leave the list without an invented amount.

**Reports leave out tax.** GST passes through the company, so a margin with tax would be wrong. Expenses count in full, because most receipts are too small to claim the tax back.

**In a report by payment date, an invoice counts once it is paid in full.** A part payment does not say which lines it is for.

**Alerts about ISP payments reach back 31 days.** Otherwise the first costs of an old link would send a message for every month since it started.

**Open core: MIT, and a folder for paid features.** Anyone can use, change and host the core. A separate folder makes it plain which licence applies to a file. Contributors keep their copyright and sign nothing, because MIT already allows the core to be used together with paid code.

**Self-hosting builds the images on the server.** Ready-made images would be quicker to install, but have to be published and kept safe. They can follow with the first numbered release.

**A migration can tell a new installation by its empty list of users.** All migrations run before the first user is made. What ships with RouteDesk can therefore be improved for new installations without changing what people already use.

**Email reports are separate from alerts.** Alerts about dozens of late invoices would be dozens of emails. A report puts them in one list, and an alert stays for what somebody must know at once. Both can be used side by side.

**Reports ship switched off.** They hold names and amounts, so somebody should look at the preview and the readers before the first one goes out.

**An ISP payment ticket that is closed by hand does not come back.** Somebody decided that there is nothing to do. The payment stays on the list of what is due, and a rejected payment does raise a new ticket.
