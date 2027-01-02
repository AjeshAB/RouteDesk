import { describe, expect, it } from "vitest";

import type { WallLink } from "@/lib/api/generated";

import { describeDownLinks } from "./describe-down-links";

function entry(id: string, place: string, locationWorks = false): WallLink {
  return {
    link: {
      link_id: id,
      code: `K-000${id}`,
      isp_name: "Example Net",
      location_id: place,
      location_name: place,
      project_id: "project",
      project_name: "Sample Project",
      recent: [],
      status: "down",
    },
    location_works: locationWorks,
  };
}

describe("describeDownLinks", () => {
  it("names the place and provider of one link", () => {
    expect(describeDownLinks([entry("1", "Sample Store")])).toEqual({
      title: "Link down at Sample Store",
      detail: "Example Net, K-0001, in Sample Project.",
      cutOff: 1,
    });
  });

  it("names every place when there are a few", () => {
    const words = describeDownLinks([
      entry("1", "North Office", true),
      entry("2", "South Office"),
    ]);
    expect(words.title).toBe("2 links went down");
    expect(words.detail).toBe("At North Office and South Office.");
    expect(words.cutOff).toBe(1);
  });

  it("counts the places after the first three", () => {
    const words = describeDownLinks(
      ["A", "B", "C", "D", "E"].map((place, index) =>
        entry(String(index), place),
      ),
    );
    expect(words.detail).toBe("At A, B, C and 2 more.");
  });

  it("names and counts a site once when two of its links went down", () => {
    const words = describeDownLinks([
      entry("1", "Sample Store"),
      entry("2", "Sample Store"),
    ]);
    expect(words.detail).toBe("At Sample Store.");
    expect(words.cutOff).toBe(1);
  });
});
