import type { WallLink } from "@/lib/api/generated";

/** How many places a toast names before it counts the rest. */
const NAMED = 3;

/** The words of a toast about links that went down at the same look. */
export interface DownWords {
  title: string;
  detail: string;
  /** How many of their sites are left with no working link. */
  cutOff: number;
}

/**
 * Words for links that went down together. One link gets its place and
 * provider. Many get one toast that names the first few places, so that a
 * power cut in a city brings one message and not fifty.
 */
export function describeDownLinks(links: WallLink[]): DownWords {
  const cutOff = new Set(
    links
      .filter((entry) => !entry.location_works)
      .map((entry) => entry.link.location_id),
  ).size;
  const [first] = links;
  if (links.length === 1 && first) {
    const { link } = first;
    return {
      title: `Link down at ${link.location_name}`,
      detail: `${link.isp_name}, ${link.code}, in ${link.project_name}.`,
      cutOff,
    };
  }
  const places = [...new Set(links.map((entry) => entry.link.location_name))];
  const named = places.slice(0, NAMED);
  const rest = places.length - named.length;
  const list =
    rest > 0
      ? `${named.join(", ")} and ${rest} more`
      : named.length > 1
        ? `${named.slice(0, -1).join(", ")} and ${named.at(-1)}`
        : (named[0] ?? "");
  return {
    title: `${links.length} links went down`,
    detail: `At ${list}.`,
    cutOff,
  };
}
