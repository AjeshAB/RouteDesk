# Self-hosting

This runs all of RouteDesk on one server: the website, the API, the monitoring program, the database, and a web server that looks after HTTPS.

## What you need

- A Linux server that is always on, with [Docker](https://docs.docker.com/engine/install/) and its Compose plugin. Building the programs takes about 4 GB of memory, 10 GB of disk and several minutes.
- A domain name that points to the server, such as `routedesk.example.com`.
- Ports 80 and 443 open to the internet, and pings allowed from the server to the outside.

To try it on your own computer, you only need Docker. Keep `DOMAIN=localhost`.

## Install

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

The second command prints a temporary password. Open `https://` followed by your domain, and log in with it.

On `localhost` the browser warns about the certificate, because nobody outside knows your computer. Continue anyway.

**Keep a copy of `.env` somewhere safe, apart from the backups.** Without `SECRETS_KEY`, the stored Wi-Fi and router passwords cannot be read again. Do not change `POSTGRES_PASSWORD` after the first start, because the database keeps the first one.

## Emails

Until you connect a mail server, RouteDesk writes its emails to the log, also those with links to reset a password. Show them with `docker compose logs api`, and let nobody else read this log.

Fill in the `SMTP_*` settings and `MAIL_FROM` in `.env` to send emails. To turn emails from customers into tickets, fill in the `IMAP_*` settings of the same mailbox as well. Then run `docker compose up -d`. In RouteDesk, Settings > Emails shows whether it works and sends you a test.

Nothing goes to customers about tickets until you switch it on there.

[Connecting a mail server](../backend/README.md#connecting-a-mail-server) says which mailboxes work.

## The public website

The address of your site opens a landing page for visitors, with a contact page and drafts of terms, privacy and refund policies. Fill in the `SITE_*` settings in `.env` with your company's name, address, email, phone and the city whose courts decide disputes, then run `docker compose up -d`. Until then the pages show placeholders such as [Company name]. Have a lawyer check the policies before you publish the site. Messages from the contact form become tickets of the type that Settings > Emails names for emails.

## Back up

Run these in `self-host`, for example every night, and copy the results to another place:

```sh
docker compose exec -T database pg_dump -U routedesk -Fc routedesk > routedesk.dump
mkdir -p files-backup
docker compose cp api:/data/files/. ./files-backup
```

The last two lines are not needed if you keep files in a bucket. Back that up where it is.

To restore on a new server, install as above with the same `.env`, but start only the database at first:

```sh
docker compose up -d --wait database
docker compose exec -T database pg_restore -U routedesk -d routedesk < routedesk.dump
docker compose up -d --build
docker compose cp ./files-backup/. api:/data/files
docker compose exec -u root api chown -R routedesk:routedesk /data/files
```

Try this once before you need it.

## Update

Make a backup first. Then:

```sh
git pull
docker compose up -d --build
```

The API updates the database by itself. Going back to an older version afterwards needs the backup.

## Keep files in a bucket

Uploaded files are kept in a Docker volume on the server. That is fine for one server, as long as you back it up. To use a private S3-compatible bucket instead, fill in the `FILES_*` settings **before the first upload**: files that are already there do not move by themselves. See [Keeping uploaded files](../backend/README.md#keeping-uploaded-files).

## Use another web server

If nginx or a load balancer already runs on ports 80 and 443, remove the `proxy` service from `compose.yml` and let yours pass requests on to port 3000 of `web`. It has to add the visitor's address to `X-Forwarded-For`, and `APP_ORIGIN` has to be the address people type in. If requests pass through more than one proxy, change `TRUSTED_PROXY_HOPS` too. [`backend/.env.example`](../backend/.env.example) explains why.

Never open port 8080 or 3000 to the internet.

## Common problems

**The site does not open, or has no certificate**: `docker compose logs proxy` says why. The domain must point to this server, and ports 80 and 443 must be open.

**Something does not start**: `docker compose ps` shows what, and `docker compose logs api` the reason.

**"password authentication failed"**: `POSTGRES_PASSWORD` was changed after the first start. Put the first one back.

**Every link is down**: the firewall probably blocks pings. See [Monitoring links](../backend/README.md#monitoring-links).

**Many links show a small loss at the same time**: the server's connection or a firewall may drop pings when many go out at once. Lower `MONITOR_PINGS_PER_SECOND` in `.env`, for example to 5000, and run `docker compose up -d`. See [How fast a round goes](../backend/README.md#monitoring-links).
