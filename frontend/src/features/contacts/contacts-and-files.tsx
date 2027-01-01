import type { Section } from "@/components/ui/section-tabs";
import { SideBySide } from "@/components/ui/side-by-side";
import { FilesPanel } from "@/features/files/files-panel";
import type { RecordOwner } from "@/lib/api/generated";

import { ContactsPanel } from "./contacts-panel";

/** The part of a record's page with its people and its files. */
export function contactsAndFiles(props: {
  owner: RecordOwner;
  canEdit: boolean;
}): Section {
  return {
    key: "contacts",
    label: "Contacts and files",
    content: (
      <SideBySide>
        <ContactsPanel {...props} />
        <FilesPanel {...props} />
      </SideBySide>
    ),
  };
}
