/** The sounds RouteDesk can play, one for each kind of outcome. */
export const SOUNDS = ["save", "delete", "status", "error"] as const;

export type Sound = (typeof SOUNDS)[number];

/** What an action plays when it succeeds. "none" keeps it quiet. */
export type ActionSound = Exclude<Sound, "error"> | "none";

/** One short tone: its pitch in hertz, and its start and length in seconds. */
export interface Tone {
  frequency: number;
  start: number;
  length: number;
}

/**
 * How each sound is made. They are drawn by the browser from these few tones,
 * so there are no sound files to load or to licence.
 *
 * Saving rises, deleting falls, a new status rings once and an error sits low.
 * All of them are short and soft, so that they confirm without startling.
 */
export const SOUND_TONES: Record<Sound, Tone[]> = {
  save: [
    { frequency: 880, start: 0, length: 0.09 },
    { frequency: 1318.5, start: 0.07, length: 0.14 },
  ],
  delete: [
    { frequency: 659.3, start: 0, length: 0.09 },
    { frequency: 440, start: 0.07, length: 0.16 },
  ],
  status: [{ frequency: 1046.5, start: 0, length: 0.22 }],
  error: [
    { frequency: 246.9, start: 0, length: 0.11 },
    { frequency: 220, start: 0.13, length: 0.16 },
  ],
};

/** How loud a tone is at its peak, out of 1. Kept low on purpose. */
export const SOUND_VOLUME = 0.08;
