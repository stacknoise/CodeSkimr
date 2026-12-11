import { describe, expect, it } from "vitest";
import { splitKeyword } from "./PseudoBlock";

describe("the keyword a line of pseudocode starts with", () => {
  it("is cut off with the blanks in front of it", () => {
    expect(splitKeyword("  for each line in order")).toEqual({
      indent: "  ",
      keyword: "for each",
      rest: " line in order",
    });
  });

  it("is found in German too", () => {
    expect(splitKeyword("wenn x > 1")).toEqual({ indent: "", keyword: "wenn", rest: " x > 1" });
  });

  it("is not a part of a longer word", () => {
    expect(splitKeyword("format the sum")).toEqual({
      indent: "",
      keyword: "",
      rest: "format the sum",
    });
  });

  it("stays plain text, markup is not interpreted", () => {
    expect(splitKeyword("<b>return</b>")).toEqual({
      indent: "",
      keyword: "",
      rest: "<b>return</b>",
    });
  });
});
