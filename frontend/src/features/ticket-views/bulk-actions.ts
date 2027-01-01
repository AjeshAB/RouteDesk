/** A change that can be made to several tickets at once. */
export interface BulkAction {
  key:
    | "assignees"
    | "status"
    | "priority"
    | "team"
    | "type"
    | "add_tags"
    | "remove_tags";
  /** Text of its button. */
  label: string;
}

/** Every such change, the most usual ones first. */
export const BULK_ACTIONS: BulkAction[] = [
  { key: "assignees", label: "Assign" },
  { key: "status", label: "Change status" },
  { key: "priority", label: "Change priority" },
  { key: "team", label: "Change team" },
  { key: "type", label: "Change type" },
  { key: "add_tags", label: "Add tags" },
  { key: "remove_tags", label: "Remove tags" },
];
