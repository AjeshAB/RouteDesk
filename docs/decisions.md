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
