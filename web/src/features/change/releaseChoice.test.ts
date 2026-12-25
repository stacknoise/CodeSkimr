import { describe, expect, it } from "vitest";
import { flagged, grouped } from "./releaseChoice";
import { RELEASE_FLAG } from "../scan/consts";

describe("releaseChoice", () => {
  it("puts the flag in front of the name", () => {
    expect(flagged("v1.0.0")).toBe(`${RELEASE_FLAG} v1.0.0`);
  });

  it("groups nothing as releases while no list was read", () => {
    expect(grouped([0, 1])).toEqual({ releases: [], snapshots: [0, 1] });
  });
});
