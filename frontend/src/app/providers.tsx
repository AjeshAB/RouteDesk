"use client";

import {
  MutationCache,
  QueryCache,
  QueryClient,
  QueryClientProvider,
} from "@tanstack/react-query";
import { useState, type ReactNode } from "react";

import { ConnectionNotice } from "@/features/connection/connection-notice";
import { ApiError } from "@/lib/api/api-error";
import { loadPage } from "@/lib/load-page";
import {
  soundAfterError,
  soundAfterSuccess,
} from "@/lib/sounds/mutation-sounds";
import { playSound } from "@/lib/sounds/play-sound";
import { useUnlockSounds } from "@/lib/sounds/use-unlock-sounds";

/** Codes that no retry can fix, with the page that can. */
const REDIRECTS: Record<string, `/${string}`> = {
  not_signed_in: "/login",
  password_change_required: "/change-password",
  two_factor_setup_required: "/two-step-sign-in",
};

/** Sends people to the right page when their session has ended. */
function handleSessionError(error: unknown) {
  const target = REDIRECTS[ApiError.from(error).code];
  if (target && window.location.pathname !== target) {
    loadPage(target);
  }
}

function createQueryClient() {
  return new QueryClient({
    queryCache: new QueryCache({ onError: handleSessionError }),
    mutationCache: new MutationCache({
      onSuccess: (_data, _input, _context, mutation) => {
        const sound = soundAfterSuccess(mutation.meta);
        if (sound) playSound(sound);
      },
      onError: (error, _input, _context, mutation) => {
        const sound = soundAfterError(mutation.meta, error);
        if (sound) playSound(sound);
        handleSessionError(error);
      },
    }),
    defaultOptions: {
      queries: {
        // Try again when the connection fails, not when the API said no.
        retry: (failures, error) =>
          failures < 2 && ApiError.from(error).code === "unreachable",
      },
    },
  });
}

/**
 * Everything that client components need around them, and the note that shows
 * while RouteDesk cannot reach its server. Changes that name a sound play it
 * once the server has answered.
 */
export function Providers({ children }: { children: ReactNode }) {
  // Kept in state so that each visitor gets their own on the server.
  const [queryClient] = useState(createQueryClient);
  useUnlockSounds();
  return (
    <QueryClientProvider client={queryClient}>
      {children}
      <ConnectionNotice />
    </QueryClientProvider>
  );
}
