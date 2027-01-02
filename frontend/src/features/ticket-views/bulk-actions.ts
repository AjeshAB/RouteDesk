import {
  CircleDot,
  Flag,
  Layers,
  type LucideIcon,
  Tag,
  TagX,
  UserPlus,
  Users,
} from "lucide-react";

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
  /** Icon in front of that text. */
  icon: LucideIcon;
}

/** Every such change, the most usual ones first. */
export const BULK_ACTIONS: BulkAction[] = [
  { key: "assignees", label: "Assign", icon: UserPlus },
  { key: "status", label: "Change status", icon: CircleDot },
  { key: "priority", label: "Change priority", icon: Flag },
  { key: "team", label: "Change team", icon: Users },
  { key: "type", label: "Change type", icon: Layers },
  { key: "add_tags", label: "Add tags", icon: Tag },
  { key: "remove_tags", label: "Remove tags", icon: TagX },
];
