import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const DIR = join(__dirname);
const LISTS = ["RecentScans.tsx", "ExternalJobs.tsx", "Snapshots.tsx"];
const VISIBLE_ROWS = 5;

describe("the lists of the tab Scan", () => {
  it("show at most five rows and scroll inside the table with a fixed head", () => {
    const css = readFileSync(join(DIR, "Lists.module.css"), "utf8");
    expect(css).toContain(`--list-visible-rows: ${VISIBLE_ROWS};`);
    expect(css).toMatch(/\.scroll\s*\{[^}]*overflow-y:\s*auto/);
    expect(css).toMatch(/\.scroll thead th\s*\{[^}]*position:\s*sticky/);
  });

  it.each(LISTS)("%s puts its table in the scrolling frame", (file) => {
    const source = readFileSync(join(DIR, file), "utf8");
    expect(source).toContain("styles.scroll");
  });
});
