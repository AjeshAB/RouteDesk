"use client";

import { RotateCw } from "lucide-react";

import { Button } from "@/components/ui/button";
import { AuthCard } from "@/features/auth/auth-card";

/** Shown when a page fails to load, most often because the API is down. */
export default function ErrorPage() {
  return (
    <AuthCard
      title="RouteDesk is not available right now"
      description="Please try again in a moment."
    >
      <Button
        icon={RotateCw}
        look="primary"
        onClick={() => window.location.reload()}
      >
        Try again
      </Button>
    </AuthCard>
  );
}
