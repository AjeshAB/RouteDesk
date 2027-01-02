"use client";

import { useEffect } from "react";

import { unlockSounds } from "./play-sound";

/**
 * Readies sounds on the first press or key, which browsers require before a
 * page may play one. Listens once and then stops.
 */
export function useUnlockSounds() {
  useEffect(() => {
    function unlock() {
      unlockSounds();
      stop();
    }
    function stop() {
      window.removeEventListener("pointerdown", unlock);
      window.removeEventListener("keydown", unlock);
    }
    window.addEventListener("pointerdown", unlock);
    window.addEventListener("keydown", unlock);
    return stop;
  }, []);
}
