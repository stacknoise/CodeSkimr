import { describe, expect, it } from "vitest";
import { clipEnd, clipStart } from "./clip";

describe("clipping the texts of a column head", () => {
  it("keeps the end of a path and the beginning of a name, with a mark where it cut", () => {
    expect(clipStart("a.very.long.module.path.here", 10, "…")).toBe("…path.here");
    expect(clipStart("short", 10, "…")).toBe("short");
    expect(clipEnd("AVeryLongClassName", 10, "…")).toBe("AVeryLong…");
    expect(clipEnd("Short", 10, "…")).toBe("Short");
  });
});
