import type {
  LocationStatus,
  ProjectStatus,
  SearchKind,
  Stage,
  StatusGroup,
  WallStatus,
} from "@/lib/api/generated";

/**
 * Words that name a kind of record, so "links" in "jio links kochi" picks the
 * kind instead of being searched for. Only plain names, because anything more
 * clever would also hide words that people do search for.
 */
export const KIND_WORDS: Record<string, SearchKind> = {
  link: "link",
  links: "link",
  location: "location",
  locations: "location",
  site: "location",
  sites: "location",
  project: "project",
  projects: "project",
  ticket: "ticket",
  tickets: "ticket",
  isp: "isp",
  isps: "isp",
  provider: "isp",
  providers: "isp",
  invoice: "invoice",
  invoices: "invoice",
  expense: "expense",
  expenses: "expense",
  contact: "contact",
  contacts: "contact",
  equipment: "equipment",
  device: "equipment",
  devices: "equipment",
  user: "user",
  users: "user",
  team: "team",
  teams: "team",
  file: "file",
  files: "file",
  login: "login",
  logins: "login",
};

/** What a phrase can ask for, beyond the words to search. */
export type StateWord =
  | { type: "monitoring"; status: WallStatus }
  | { type: "stage"; stage: Stage }
  | { type: "ticket_group"; group: StatusGroup }
  | { type: "project_status"; status: ProjectStatus }
  | { type: "location_status"; status: LocationStatus };

/**
 * Words that say where something stands, by the kind that they belong to.
 * Longer phrases come first, so "on hold" wins over "on".
 */
export const STATE_WORDS: {
  words: string[];
  kind: SearchKind;
  state: StateWord;
}[] = [
  {
    words: ["not feasible", "unfeasible"],
    kind: "link",
    state: { type: "stage", stage: "not_feasible" },
  },
  {
    words: ["network check", "noc check"],
    kind: "link",
    state: { type: "stage", stage: "noc_check" },
  },
  {
    words: ["on hold"],
    kind: "project",
    state: { type: "project_status", status: "on_hold" },
  },
  {
    words: ["down", "offline", "outage"],
    kind: "link",
    state: { type: "monitoring", status: "down" },
  },
  {
    words: ["weak", "slow", "unstable"],
    kind: "link",
    state: { type: "monitoring", status: "weak" },
  },
  { words: ["live"], kind: "link", state: { type: "stage", stage: "live" } },
  {
    words: ["blocked"],
    kind: "link",
    state: { type: "stage", stage: "blocked" },
  },
  {
    words: ["terminated"],
    kind: "link",
    state: { type: "stage", stage: "terminated" },
  },
  {
    words: ["requested"],
    kind: "link",
    state: { type: "stage", stage: "requested" },
  },
  {
    words: ["ordered"],
    kind: "link",
    state: { type: "stage", stage: "ordered" },
  },
  {
    words: ["installation", "installing"],
    kind: "link",
    state: { type: "stage", stage: "installation" },
  },
  {
    words: ["open", "unresolved"],
    kind: "ticket",
    state: { type: "ticket_group", group: "open" },
  },
  {
    words: ["paused", "waiting"],
    kind: "ticket",
    state: { type: "ticket_group", group: "paused" },
  },
  {
    words: ["resolved", "solved"],
    kind: "ticket",
    state: { type: "ticket_group", group: "resolved" },
  },
  {
    words: ["closed"],
    kind: "ticket",
    state: { type: "ticket_group", group: "resolved" },
  },
  {
    words: ["closed"],
    kind: "project",
    state: { type: "project_status", status: "closed" },
  },
  {
    words: ["closed"],
    kind: "location",
    state: { type: "location_status", status: "closed" },
  },
  {
    words: ["active"],
    kind: "project",
    state: { type: "project_status", status: "active" },
  },
  {
    words: ["active"],
    kind: "location",
    state: { type: "location_status", status: "active" },
  },
  {
    words: ["planned"],
    kind: "location",
    state: { type: "location_status", status: "planned" },
  },
];

/**
 * Small words of a question that no record needs, such as "in" in "links in
 * Kochi". They are only left out once something else in the text was
 * understood, so a search for a name with "in" in it still works.
 */
export const FILLER_WORDS = new Set([
  "a",
  "all",
  "an",
  "and",
  "any",
  "are",
  "at",
  "by",
  "find",
  "for",
  "from",
  "get",
  "in",
  "is",
  "list",
  "me",
  "my",
  "near",
  "of",
  "on",
  "show",
  "that",
  "the",
  "which",
  "with",
]);
