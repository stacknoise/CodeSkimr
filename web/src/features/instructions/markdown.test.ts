import { describe, expect, it } from "vitest";
import { markLines } from "./diff";
import { parseBlocks } from "./markdown";

describe("the blocks of a text", () => {
  it("reads headings, paragraphs, lists and fenced code", () => {
    const text =
      "### Order\n\nReserve **first**.\nThen pay.\n\n- one\n- two\n\n```\nA();\n\nB();\n```";
    expect(parseBlocks(text)).toEqual([
      { kind: "heading", level: 3, text: "Order" },
      { kind: "paragraph", text: "Reserve **first**.\nThen pay." },
      { kind: "list", items: ["one", "two"] },
      { kind: "code", text: "A();\n\nB();" },
    ]);
  });

  it("runs a fence that is never closed to the end and keeps HTML as text", () => {
    expect(parseBlocks("```\n<img src=x onerror=alert(1)>")).toEqual([
      { kind: "code", text: "<img src=x onerror=alert(1)>" },
    ]);
  });

  it("ends a paragraph at a list", () => {
    expect(parseBlocks("text\n- item")).toEqual([
      { kind: "paragraph", text: "text" },
      { kind: "list", items: ["item"] },
    ]);
  });
});

describe("the lines of a conflict", () => {
  it("marks the lines the other version does not have", () => {
    expect(markLines("a\nb\nc", "a\nx\nc")).toEqual([
      { text: "a", changed: false },
      { text: "b", changed: true },
      { text: "c", changed: false },
    ]);
  });
});
