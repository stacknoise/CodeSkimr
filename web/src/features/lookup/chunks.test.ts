import { describe, expect, it } from "vitest";
import { chunksOf } from "./chunks";

describe("chunksOf", () => {
  it("keeps short code in one stretch", () => {
    expect(chunksOf("a\nb", 100)).toEqual(["a\nb"]);
  });

  it("cuts at line breaks so that no stretch is longer than the limit", () => {
    const text = ["aaaa", "bbbb", "cccc", "dd"].join("\n");
    const chunks = chunksOf(text, 10);
    expect(chunks).toEqual(["aaaa\nbbbb", "cccc\ndd"]);
    expect(chunks.join("\n")).toBe(text);
  });

  it("gives a line that is too long a stretch of its own", () => {
    expect(chunksOf("a\nbbbbbbbbbbbb\nc", 5)).toEqual(["a", "bbbbbbbbbbbb", "c"]);
  });

  it("returns one empty stretch for no code", () => {
    expect(chunksOf("", 5)).toEqual([""]);
  });
});
