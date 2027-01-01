import { describe, expect, it } from "vitest";

import { placeInAddress, placeInput } from "./place";

describe("placeInAddress", () => {
  it("takes the most exact place", () => {
    expect(placeInAddress({ project: "p", link: "l" })).toEqual({
      kind: "link",
      id: "l",
    });
  });

  it("ignores what is missing, empty or repeated", () => {
    expect(placeInAddress({})).toBeNull();
    expect(placeInAddress({ link: "", location: ["a", "b"] })).toBeNull();
  });
});

describe("placeInput", () => {
  it("names only the place itself", () => {
    expect(placeInput({ kind: "location", id: "a" })).toEqual({
      project_id: null,
      location_id: "a",
      link_id: null,
    });
  });
});
