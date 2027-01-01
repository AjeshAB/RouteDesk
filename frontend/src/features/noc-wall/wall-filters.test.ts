import { describe, expect, it } from "vitest";

import {
  fromSettings,
  isChanged,
  NO_WALL_FILTERS,
  toSettings,
  toWallQuery,
} from "./wall-filters";

const PROJECT = "0195a3c0-0000-7000-8000-000000000001";

describe("wall filters", () => {
  it("leaves out what is not chosen", () => {
    expect(toWallQuery(NO_WALL_FILTERS)).toEqual({});
    expect(
      toWallQuery({ ...NO_WALL_FILTERS, status: "down", sort: "newest" }),
    ).toEqual({ status: "down", sort: "newest" });
  });

  it("keeps a saved filter the same way round", () => {
    const filters = {
      ...NO_WALL_FILTERS,
      project: PROJECT,
      region: "IN-KL",
      status: "weak",
    };
    const settings = toSettings(filters);
    expect(settings.project_id).toBe(PROJECT);
    expect(settings.search).toBeNull();
    expect(fromSettings(settings, "f1")).toEqual({ ...filters, saved: "f1" });
  });

  it("notices a change but not the name of the saved filter", () => {
    const filters = { ...NO_WALL_FILTERS, project: PROJECT, saved: "f1" };
    const settings = toSettings(filters);
    expect(isChanged(filters, settings)).toBe(false);
    expect(isChanged({ ...filters, isp: "x" }, settings)).toBe(true);
  });
});
