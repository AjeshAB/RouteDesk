/** Where the choice is kept, in this browser only. */
export const SOUND_SETTING_KEY = "routedesk-sounds";

/** A choice made while storage was blocked. */
let memory: boolean | undefined;

/** Sent in this tab when the choice changes. `storage` only reaches others. */
const CHANGE_EVENT = "routedesk-sounds-change";

/**
 * Reads a stored choice. Without one, sounds are on, unless the device asks for
 * less motion: people who turn that on often want a calmer screen in general.
 */
export function parseSoundSetting(
  value: string | null,
  prefersReducedMotion: boolean,
): boolean {
  if (value === "on") return true;
  if (value === "off") return false;
  return !prefersReducedMotion;
}

/** Whether sounds are on in this browser. */
export function readSoundsOn(): boolean {
  if (typeof window === "undefined") return false;
  let stored: string | null = null;
  try {
    stored = window.localStorage.getItem(SOUND_SETTING_KEY);
  } catch {
    // Storage can be blocked. Then the device's preference decides.
  }
  return parseSoundSetting(
    stored,
    window.matchMedia("(prefers-reduced-motion: reduce)").matches,
  );
}

/** Keeps the choice for this browser and tells whoever shows it. */
export function saveSoundsOn(isOn: boolean) {
  try {
    window.localStorage.setItem(SOUND_SETTING_KEY, isOn ? "on" : "off");
    memory = undefined;
  } catch {
    // Nothing to keep it in. It still applies until the page reloads.
    memory = isOn;
  }
  window.dispatchEvent(new Event(CHANGE_EVENT));
}

/** The current choice, including one that storage could not keep. */
export function soundsAreOn(): boolean {
  return memory ?? readSoundsOn();
}

/** Calls `onChange` whenever the choice changes, here or in another tab. */
export function watchSoundSetting(onChange: () => void): () => void {
  window.addEventListener(CHANGE_EVENT, onChange);
  window.addEventListener("storage", onChange);
  return () => {
    window.removeEventListener(CHANGE_EVENT, onChange);
    window.removeEventListener("storage", onChange);
  };
}
