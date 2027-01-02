import { expect, test } from "vitest";

import { SOUND_TONES, SOUND_VOLUME, SOUNDS } from "./sound";

test("every sound is short and soft", () => {
  for (const sound of SOUNDS) {
    const tones = SOUND_TONES[sound];
    expect(tones.length).toBeGreaterThan(0);
    const end = Math.max(...tones.map((tone) => tone.start + tone.length));
    expect(end).toBeLessThanOrEqual(0.4);
    for (const tone of tones) {
      expect(tone.frequency).toBeGreaterThan(100);
      expect(tone.frequency).toBeLessThan(2000);
    }
  }
  expect(SOUND_VOLUME).toBeLessThanOrEqual(0.15);
});
