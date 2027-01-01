import { useContext, type ReactNode } from "react";

import { TextLink } from "@/components/ui/text-link";
import { usePortalPath } from "@/features/auth/use-portal-path";

import { SampleContext } from "./sample-context";

interface RecordLinkProps {
  /** Address inside the portal, such as "/links/1". */
  path: string;
  children: ReactNode;
}

/** Opens a record. With sample data only its name, as it has no page. */
export function RecordLink({ path, children }: RecordLinkProps) {
  const portalPath = usePortalPath();
  const isSample = useContext(SampleContext);
  if (isSample) return <strong className="font-semibold">{children}</strong>;
  return <TextLink href={portalPath(path)}>{children}</TextLink>;
}
