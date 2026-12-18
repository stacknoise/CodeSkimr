// The rule "scroll bars follow the theme" (docs/design.md, section 8): no style file sets
// `scrollbar-color` or `scrollbar-width`, because in Chromium (WebView2) either property switches the
// `::-webkit-scrollbar` rules of `app/global.css` off and the system bar with its arrows comes back.
import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { styleFiles } from "./sourceFiles";

const FORBIDDEN = /scrollbar-(color|width)\s*:/;

describe("scroll bars", () => {
  it("no style file sets scrollbar-color or scrollbar-width", () => {
    const found = styleFiles().filter((file) => FORBIDDEN.test(readFileSync(file, "utf8")));
    expect(found).toEqual([]);
  });
});
