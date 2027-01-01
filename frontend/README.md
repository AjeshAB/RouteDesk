# RouteDesk frontend

The website for both portals, in Next.js and TypeScript. See [AGENTS.md](../AGENTS.md) for the rules of the code.

## Set up

Start the [backend](../backend/README.md) first, then:

```sh
npm install
npm run dev
```

Open <http://localhost:3000>. If the API is not on `http://127.0.0.1:8080`, copy `.env.example` to `.env.local` and set `API_URL`. `npm run build` stores this address, so set it before building too.

## Commands

| Command                                         | What it does                                                 |
| ----------------------------------------------- | ------------------------------------------------------------ |
| `npm run dev`                                   | Starts the website and reloads on changes                    |
| `npm run build`, `npm start`                    | Builds and runs the production version                       |
| `npm run lint`, `npm run typecheck`, `npm test` | Checks                                                       |
| `npm run format`                                | Formats all files                                            |
| `npm run api:generate`                          | Updates the API client after the backend changed. Needs Rust |

## Layout

```
src/
  app/                  pages only
    (public)/           landing page, contact page and policies
    (auth)/             login and passwords
    (operations)/       operations portal
    (customer)/         customer portal
  features/<feature>/   components, data hooks and rules of one feature
  components/ui/        buttons, fields, tables and other shared parts
  components/layout/    frame of the portals, and the menu
  lib/api/generated/    API client. Generated, do not edit
  lib/auth/             who is signed in and what they may do
  features/demo/        sample data for the page /demo
  features/public-site/ the public website, its animations and policies
  styles/globals.css    colours, corners and type
```

## How things work

**Loading data.** Client components use hooks such as `useUsers`, built on TanStack Query. `unwrap` turns an API answer into data or an `ApiError`, whose `fields` go straight to the form fields.

**Protecting pages.** Each portal's layout calls `requirePortal`, and pages wrap their content in `RequirePermission`. This decides what people see. The API checks everything again.

**The look.** Use the names from `globals.css`, such as `bg-panel` and `text-ink-muted`, never fixed colours such as `text-white`. Each name holds a light and a dark colour, so dark mode works without `dark:` classes. Text on a filled `bg-brand` or `bg-bad` is `text-on-brand` or `text-on-bad`. Emerald is for actions and for what is selected, `info` (blue) for neutral states, and `good`, `warn` and `bad` for how something is doing.

**Light and dark.** Pages follow the device until someone chooses a theme. The choice is kept in a cookie, so the server sends the right colours at once and the page does not flash.

**The menu.** `components/layout/navigation.ts` lists the areas, which are the icons of the first bar, and the pages of each, which are in the second. Add a new page there. The breadcrumb, the search and the phone menu follow. Pages that are reached through another one, such as locations through projects, have no entry: list their address in `alsoHolds` of the entry they belong to, and give their `PageHeader` a `trail` back up.

**Long pages.** Split them with `SectionTabs`, which shows one part at a time and keeps its name in the address. Use `Fold` for groups of inputs, `SideBySide` for two short panels, and `MoreMenu` for what is rarely done to a record. Tables scroll by themselves.

**Drop-down lists.** Use `SelectField` in forms, `FilterSelect` above tables and `Select` elsewhere, never the `<select>` of the browser. Lists of more than 8 entries get a search box. `Menu` is for actions. All of them open with `usePopup`.

**The map.** `features/site-map` draws it with Leaflet from the files in `public/map`. To use the borders of another viewpoint, run `sh scripts/map/build-map.sh usa`, or one of the others that Natural Earth has, and commit the result.

## Common problems

**"RouteDesk is not available right now"**: the API is not running, or `API_URL` is wrong.

**Saving or logging in is refused with "This request did not come from RouteDesk"**: open the site at the address in the backend's `APP_ORIGIN`.
