# RouteDesk backend

The API and the monitoring program, in Rust with Axum and PostgreSQL. See [docs/architecture.md](../docs/architecture.md) for how it works and [AGENTS.md](../AGENTS.md) for the rules of the code.

## Set up

```sh
docker compose up -d        # in the repository root
cp .env.example .env        # every setting is explained in the file
openssl rand -hex 32        # put the result after SECRETS_KEY= in .env
cargo run --bin create_admin -- you@example.com "Your Name"
cargo run
```

`create_admin` prints a temporary password. Run it again with another email if nobody can log in as Admin any more.

## Commands

| Command | What it does |
| --- | --- |
| `cargo run` | Starts the API on port 8080 and applies new migrations |
| `cargo run --bin worker` | Starts the monitoring program, which pings the links |
| `cargo run --bin create_admin -- <email> <name>` | Creates an Admin |
| `cargo run --bin export_openapi` | Prints the description of the API |
| `cargo test --workspace` | Runs all tests. Needs the database, and gives each test its own copy |
| `cargo clippy --workspace --all-targets` | Looks for mistakes |
| `cargo sqlx prepare --workspace -- --all-targets` | Updates `.sqlx` after a query changed |

The last one needs `cargo install sqlx-cli --no-default-features --features postgres,rustls`, and a database with all migrations: start the API once, or run `sqlx migrate run`.

## Layout

```
migrations/            numbered SQL files, applied in order
crates/
  common/              settings, password hashing, encryption, random secrets
  domain/              rules and record types
    src/access/        modules, permissions and the signed-in person
    src/fields/        the optional details of every kind of record
  db/                  SQL, one file per record type
  integrations/        email, file storage and pings
  documents/           PDF files and the fonts for them
  services/            use cases, one file each
  api/
    src/routes/        one folder per feature, one file per endpoint
    src/extractors/    reading the login, the input and the visitor's address
    src/middleware/    checks on every request
    src/bin/           command line tools
    tests/             tests of the whole API
```

## Errors

Every error has the same shape. `fields` is only there when input was not valid.

```json
{
  "code": "validation",
  "message": "Please check the highlighted fields.",
  "fields": { "email": "Another user already has this email address." }
}
```

## Keeping uploaded files

Files are kept in a bucket if `FILES_BUCKET` is set, and otherwise in the folder `FILES_FOLDER`. A folder is enough for development and for a single server, as long as you back it up. Several servers need a bucket.

1. Create a bucket in Amazon S3, Cloudflare R2, DigitalOcean Spaces, MinIO or any other S3-compatible storage. Keep it private.
2. Create an access key that can read, write and delete objects in this bucket, and nothing else.
3. Fill in the `FILES_*` settings. Leave `FILES_ENDPOINT` empty for Amazon S3.
4. Start the API. It writes, reads and deletes a small test object, and the log says "the bucket for files is ready" or what is wrong.

## Monitoring links

`cargo run --bin worker` pings each live link with a static IP address once a minute. It needs only `DATABASE_URL`, and like the API it applies new migrations. Run it next to the API and let the system restart it, for example with systemd. A second copy does no harm: only one of them checks at a time.

**Where to run it.** On a server with a reliable connection. Uptime is measured from there, so it says whether a link can be reached from that server. Links without a static IP address cannot be reached this way.

**Permission to ping.** The program stops at once with an error if the system does not let it send pings. On Linux, do one of these. The API needs the same for "Ping now".

- Allow pings for every program: put `net.ipv4.ping_group_range = 0 2147483647` in `/etc/sysctl.d/60-ping.conf` and run `sudo sysctl --system`. Many distributions have this already.
- Or allow it for one program: `sudo setcap cap_net_raw+ep target/release/worker`. Repeat this after each build.

The firewall has to let ICMP echo requests out and the answers in.

**When our own connection fails.** If a link does not answer, the program also pings the addresses in `MONITOR_REFERENCE_ADDRESSES`. If none of them answers, the server itself is offline, and the check is thrown away instead of showing every link as down.

**How much it stores.** About 1,440 rows per link and day. Single checks are deleted after 30 days. Sums for each half hour and all outages are kept.

## Connecting a mail server

Without one, `LogMailer` writes every email to the log. [`.env.example`](.env.example) explains the settings:

- **Sending** needs `SMTP_HOST`, `MAIL_FROM` and usually a user name and password.
- **Receiving** needs `IMAP_HOST` and the login of the mailbox. Use a mailbox that is only for support, because everything that arrives in it can become a ticket.

Alerts, password links and the reports under Settings > Email reports go out through the same account.

Ticket settings > Emails shows whether both work, sends a test, and lists what became of each email.

RouteDesk reads the mailbox every 30 seconds. It deletes nothing, marks nothing as read, and leaves out what was there before it was connected.

**The mailbox must accept a user name and password.** Signing in through Microsoft or Google (OAuth) is not built.

- Many mail hosts accept the password of the mailbox.
- Google no longer accepts the normal password of an account. An app password may work, if your organisation allows it.
- Microsoft 365 no longer lets programs read a mailbox with a password, and is switching off sending with one too. Use another mailbox, or only send, through a mail service.

So that emails do not land in spam, the domain in `MAIL_FROM` needs the SPF and DKIM records that your mail host gives you.

To try it without a real mailbox, run any mail server for tests that speaks SMTP and IMAP, such as GreenMail, with `SMTP_SECURITY=none` and `IMAP_SECURITY=none`.

## Common problems

**`setting DATABASE_URL is missing`**: copy `.env.example` to `.env`, and run commands from the `backend` folder.

**`setting SECRETS_KEY is missing`**: run `openssl rand -hex 32` and put the result after `SECRETS_KEY=` in `.env`. Keep the same key afterwards. Passwords stored with another key cannot be read.

**The worker stops with "pings are not allowed" or "permission denied"**: see [Monitoring links](#monitoring-links).

**Every link is down**: the firewall of the server probably blocks pings. Try `ping 1.1.1.1` and the address of a link from there.

**A changed query does not compile with "no cached data"**: start the database, or run the `prepare` command above.

**Every change is refused with `foreign_origin`**: `APP_ORIGIN` must be exactly the address in the browser, including the port. `localhost` and `127.0.0.1` count as different.

**Login works but the next page asks to log in again**: `COOKIE_SECURE=true` needs HTTPS. Set it to `false` for local work.
