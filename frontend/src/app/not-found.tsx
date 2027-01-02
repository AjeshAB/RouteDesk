import { House } from "lucide-react";

import { ButtonLink } from "@/components/ui/button";
import { AuthCard } from "@/features/auth/auth-card";

/** Shown for addresses that do not exist. */
export default function NotFoundPage() {
  return (
    <AuthCard title="This page does not exist">
      <ButtonLink icon={House} look="primary" href="/">
        Go to the start page
      </ButtonLink>
    </AuthCard>
  );
}
