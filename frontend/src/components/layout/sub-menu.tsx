import type { Place } from "./find-place";
import { PageLinks } from "./page-links";

/** The second bar of the menu: the pages of the open area. */
export function SubMenu({ place }: { place: Place }) {
  return (
    <nav
      aria-label={place.area.label}
      className="rounded-panel border-line bg-panel sticky top-3 hidden max-h-[calc(100vh-1.5rem)] min-h-[calc(100vh-1.5rem)] w-52 shrink-0 flex-col overflow-y-auto border p-3 lg:flex"
    >
      <span className="px-2.5 pt-1 pb-3 text-lg font-semibold">
        {place.area.label}
      </span>
      <PageLinks area={place.area} current={place.item} />
    </nav>
  );
}
