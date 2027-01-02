"use client";

import { useSyncExternalStore } from "react";

import { playSound } from "./play-sound";
import { saveSoundsOn, soundsAreOn, watchSoundSetting } from "./sound-setting";

/** Whether sounds are on in this browser, and a way to turn them on or off. */
export function useSoundSetting() {
  const isOn = useSyncExternalStore(
    watchSoundSetting,
    soundsAreOn,
    // The server cannot know, so the first drawing shows them off.
    () => false,
  );
  const choose = (next: boolean) => {
    saveSoundsOn(next);
    // A sample, so that people hear what they turned on.
    if (next) playSound("save");
  };
  return { isOn, choose };
}
