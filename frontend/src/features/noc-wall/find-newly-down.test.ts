import { describe, expect, it } from "vitest";

import type { MonitoringStatus, WallLink } from "@/lib/api/generated";

import { findNewlyDown } from "./find-newly-down";

function entry(id: string, status: MonitoringStatus): WallLink {
  return {
    link: {
      link_id: id,
      code: `K-${id}`,
      isp_name: "Example Net",
      location_id: "location",
      location_name: "Sample Store",
      project_id: "project",
      project_name: "Sample Project",
      recent: [],
      status,
    },
    location_works: false,
  };
}

describe("findNewlyDown", () => {
  it("counts nothing as new at the first look", () => {
    const change = findNewlyDown(null, [entry("1", "down")]);
    expect(change.newlyDown).toEqual([]);
    expect(change.downIds).toEqual(["1"]);
  });

  it("finds the links that went down since the last look", () => {
    const change = findNewlyDown(new Set(["1"]), [
      entry("1", "down"),
      entry("2", "down"),
      entry("3", "weak"),
    ]);
    expect(change.newlyDown.map((e) => e.link.link_id)).toEqual(["2"]);
    expect(change.downIds).toEqual(["1", "2"]);
  });

  it("counts a link again when it goes down a second time", () => {
    const backUp = findNewlyDown(new Set(["1"]), []);
    const again = findNewlyDown(new Set(backUp.downIds), [entry("1", "down")]);
    expect(again.newlyDown.map((e) => e.link.link_id)).toEqual(["1"]);
  });

  it("does not count a weak link as down", () => {
    expect(findNewlyDown(new Set(), [entry("1", "weak")]).newlyDown).toEqual(
      [],
    );
  });
});
