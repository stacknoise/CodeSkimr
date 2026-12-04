// The rule "code is shown with `shared/code/Code`" (docs/design.md, section 7, ADR 0169): a plain
// `<pre>` block outside `shared/code` has to name why it is no code with the marker `code-plain:`.
// The marker counts for the whole file, so it also excuses a later real code block there (review
// of #1250); keep a file with the marker to one kind of block. Files that show code or data in a plain block are in `KNOWN_GAPS` (issue #1249); it may only shrink.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { componentFiles, SRC } from "../../tests/sourceFiles";

const PLAIN = /<pre[\s>]/;
const MARKER = "code-plain:";
const OWN_FOLDER = "shared/code/";
const KNOWN_GAPS = [
  "features/instructions/ConflictDialog.tsx",
  "features/instructions/MarkdownView.tsx",
  "features/instructions/ReviewDetail.tsx",
  "features/layers/SuggestDialog.tsx",
  "features/mcplog/Detail.tsx",
  "features/projects/Level2Panel.tsx",
  "features/rules/RuleForms.tsx",
];

const relative = (file: string) => file.slice(SRC.length + 1).replaceAll("\\", "/");
const plainBlock = (code: string) => PLAIN.test(code) && !code.includes(MARKER);

describe("code blocks", () => {
  it("use the shared Code component, or name why not, file by file", () => {
    const plain = componentFiles()
      .filter((file) => !relative(file).startsWith(OWN_FOLDER))
      .filter((file) => plainBlock(readFileSync(file, "utf8")))
      .map(relative)
      .filter((file) => !KNOWN_GAPS.includes(file));
    expect(plain).toEqual([]);
  });

  it("keeps the list of known gaps honest: a file that is clean now leaves it", () => {
    const clean = KNOWN_GAPS.filter((file) => !plainBlock(readFileSync(join(SRC, file), "utf8")));
    expect(clean).toEqual([]);
  });
});
