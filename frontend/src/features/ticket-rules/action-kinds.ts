import type { RuleAction } from "@/lib/api/generated";

/** What the kinds of actions are called. */
export const ACTION_KINDS: Record<RuleAction["kind"], string> = {
  priority: "Set the priority",
  team: "Give it to a team",
  assign: "Assign it to people",
  status: "Set the status",
  details: "Fill in a detail",
  add_tags: "Add tags",
  note: "Write a note",
  reply: "Send a saved reply",
  notify: "Tell colleagues",
};

/** The kinds as entries of a drop-down list. */
export const ACTION_OPTIONS = Object.entries(ACTION_KINDS).map(
  ([value, label]) => ({ value, label }),
);

/** A new action, which still needs its values. */
export function startAction(kind: RuleAction["kind"]): RuleAction {
  switch (kind) {
    case "priority":
      return { kind, priority_id: "" };
    case "team":
      return { kind, team_id: "" };
    case "assign":
      return { kind, user_ids: [] };
    case "status":
      return { kind, status_id: "" };
    case "details":
      return { kind, details: {} };
    case "add_tags":
      return { kind, tags: [] };
    case "note":
      return { kind, text: "" };
    case "reply":
      return { kind, saved_reply_id: "" };
    case "notify":
      return { kind, leads_of: null, assignees: true, user_ids: [], text: "" };
  }
}
