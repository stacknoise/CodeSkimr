import { describe, expect, it } from "vitest";
import { manualUrl } from "./helpUrl";

describe("manualUrl", () => {
  it("opens the manual in the language of the UI", () => {
    expect(manualUrl("de")).toBe("/manual/index.html?lang=de");
    expect(manualUrl("en")).toBe("/manual/index.html?lang=en");
  });
});
