// The rule "code is shown with `shared/code/Code`" (docs/design.md, section 7, ADR 0169): a plain
// `<pre>` block outside `shared/code` has to name why it is no code with the marker `code-plain:`.
// The marker counts for the whole file, so it also excuses a later real code block there (review
// of #1250); keep a file with the marker to one kind of block. A `<pre>` that holds a `<Code>` is
// fine: the `<pre>` is the frame, `Code` draws the text. `KNOWN_GAPS` is empty (issue #1249); it
// may only shrink.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { componentFiles, SRC } from "../../tests/sourceFiles";

const PLAIN = /<pre[\s>]/;
const MARKER = "code-plain:";
// `<Code` followed by a space, `/` or `>`: a name like `<CodeBlock` is no use of the component.
const SHARED = /<Code[\s/>]/;
const OWN_FOLDER = "shared/code/";
const KNOWN_GAPS: string[] = [];

const relative = (file: string) => file.slice(SRC.length + 1).replaceAll("\\", "/");
const plainBlock = (code: string) =>
  PLAIN.test(code) && !code.includes(MARKER) && !SHARED.test(code);

describe("code blocks", () => {
  it("counts only the component Code as the shared one, not a name that starts with it", () => {
    const pre = "<pre>x</pre>";
    expect(plainBlock(`${pre}<Code text={x} />`)).toBe(false);
    expect(plainBlock(`${pre}<Code>`)).toBe(false);
    expect(plainBlock(`${pre}<Code\n text={x} />`)).toBe(false);
    expect(plainBlock(`${pre}<CodeBlock text={x} />`)).toBe(true);
    expect(plainBlock(`${pre}<CodeLine>`)).toBe(true);
  });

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
