import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Finding } from "./types";

const run = vi.fn();
vi.mock("../../shared/api/commands", () => ({ runCommand: run }));

const PROJECT = 1;
const QUESTION = {
  project: PROJECT,
  filter: { text: "", rule: "", severity: "", language: null },
  sort: null,
  showKnown: false,
};

function answerWith(findings: Finding[]) {
  return {
    findings,
    shown: findings.length,
    listed: findings.length,
    rules: [],
    severities: [],
    next_offset: null,
  };
}

describe("findingsWindow", () => {
  beforeEach(() => {
    vi.resetModules();
    run.mockReset();
  });

  it("keeps the very rows when the same findings are asked for again", async () => {
    const { findingRows, loadFindings } = await import("./findingsWindow");
    const first = [{ path: "a.cs", line: 1 }] as unknown as Finding[];
    run.mockResolvedValueOnce(answerWith(first));
    await loadFindings(QUESTION);
    const held = findingRows();
    run.mockResolvedValueOnce(answerWith(JSON.parse(JSON.stringify(first))));
    await loadFindings(QUESTION);
    expect(findingRows()).toBe(held);
  });

  it("takes the new rows when the findings differ", async () => {
    const { findingRows, loadFindings } = await import("./findingsWindow");
    run.mockResolvedValueOnce(answerWith([{ path: "a.cs", line: 1 }] as unknown as Finding[]));
    await loadFindings(QUESTION);
    const second = [{ path: "b.cs", line: 2 }] as unknown as Finding[];
    run.mockResolvedValueOnce(answerWith(second));
    await loadFindings(QUESTION);
    expect(findingRows()).toEqual(second);
  });
});
