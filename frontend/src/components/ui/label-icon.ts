import {
  Ban,
  Banknote,
  Check,
  CircleMinus,
  KeyRound,
  LogOut,
  type LucideIcon,
  Plus,
  Save,
  Send,
  Trash2,
  Upload,
} from "lucide-react";

/** Icons for the first words of a label, the longest words first. */
const BY_START: [string, LucideIcon][] = [
  ["Reset password", KeyRound],
  ["Record payment", Banknote],
  ["Take off", CircleMinus],
  ["Log out", LogOut],
  ["Save", Save],
  ["Add", Plus],
  ["Create", Plus],
  ["Delete", Trash2],
  ["Remove", CircleMinus],
  ["Issue", Send],
  ["Send", Send],
  ["Reject", Ban],
  ["Upload", Upload],
];

/**
 * The icon for the main button of a form or a question, chosen from its label,
 * so that "Save changes" and "Add contact" look the same in every window.
 * Labels it does not know get a tick.
 */
export function labelIcon(label: string): LucideIcon {
  const found = BY_START.find(
    ([start]) => label === start || label.startsWith(`${start} `),
  );
  return found ? found[1] : Check;
}
