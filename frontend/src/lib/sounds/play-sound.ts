import { SOUND_TONES, SOUND_VOLUME, type Sound } from "./sound";
import { soundsAreOn } from "./sound-setting";

/** Made on first use, so that pages that never play a sound never make one. */
let context: AudioContext | undefined;

function audio(): AudioContext | undefined {
  if (typeof window === "undefined" || !("AudioContext" in window)) {
    return undefined;
  }
  context ??= new AudioContext();
  return context;
}

/**
 * Browsers only let a page make sound after someone has pressed or typed on
 * it. Called from the first press, so that later sounds, which follow a reply
 * from the server, are allowed to play.
 */
export function unlockSounds() {
  if (!soundsAreOn()) return;
  const ready = audio();
  if (ready?.state === "suspended") void ready.resume();
}

/**
 * Plays a sound, if sounds are on and the page is in view. Fails quietly:
 * a sound is a confirmation, never the only one.
 */
export function playSound(sound: Sound) {
  if (!soundsAreOn() || document.hidden) return;
  const ready = audio();
  if (!ready) return;
  if (ready.state === "suspended") {
    // Allowed only once the page has been used. Otherwise it stays quiet.
    void ready.resume().catch(() => undefined);
  }
  const now = ready.currentTime;
  for (const tone of SOUND_TONES[sound]) {
    const oscillator = ready.createOscillator();
    const gain = ready.createGain();
    const start = now + tone.start;
    const end = start + tone.length;
    oscillator.type = sound === "error" ? "triangle" : "sine";
    oscillator.frequency.value = tone.frequency;
    // A quick rise and a soft fall, so that tones do not click.
    gain.gain.setValueAtTime(0.0001, start);
    gain.gain.exponentialRampToValueAtTime(SOUND_VOLUME, start + 0.012);
    gain.gain.exponentialRampToValueAtTime(0.0001, end);
    oscillator.connect(gain).connect(ready.destination);
    oscillator.start(start);
    oscillator.stop(end + 0.02);
  }
}
