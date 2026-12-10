import { describe, expect, it } from "vitest";
import { splitInlineCode } from "./inlineCode";

describe("splitInlineCode", () => {
  it("marks the spans between backticks as code", () => {
    expect(splitInlineCode("Calls `foo` twice")).toEqual([
      { code: false, text: "Calls " },
      { code: true, text: "foo" },
      { code: false, text: " twice" },
    ]);
  });

  it("keeps a lonely backtick as plain text", () => {
    expect(splitInlineCode("a `b` c `d")).toEqual([
      { code: false, text: "a " },
      { code: true, text: "b" },
      { code: false, text: " c `d" },
    ]);
  });

  it("returns plain text unchanged", () => {
    expect(splitInlineCode("nothing")).toEqual([{ code: false, text: "nothing" }]);
  });
});
