# Security policy

RouteDesk stores passwords of routers, customer contacts and invoices, so reports about security are very welcome.

## Report a problem

**Do not open a public issue.** Use the [private report form](https://github.com/AjeshAB/RouteDesk/security/advisories/new) on GitHub. Only you and the maintainer can read it.

Please say:

- what an attacker could do, and what access they need for it
- the steps to repeat it, on your own installation and with made-up data
- the commit you tested

We aim to answer within a week, tell you whether we can confirm the problem, and keep you informed until it is fixed. Please give us time to fix it before you write about it in public. We name you in the announcement if you wish.

## Which versions get fixes

There are no numbered releases yet. Fixes go into the `main` branch, so keep your installation up to date with it.

## Fair testing

Test only on installations that are yours. Do not read or change the data of others, and do not overload or interrupt a service.

## Known limits

These are documented and need no report:

- Emails are written to the API's log until a mail server is connected, including password reset links. Whoever can read the log can use them.
- Whoever has both the database and `SECRETS_KEY` can read the stored router and Wi-Fi passwords.
- `docker-compose.yml` in the root of the repository has a well-known password and is for development only.
