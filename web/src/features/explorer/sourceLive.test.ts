import { describe, expect, it } from "vitest";
import { answer, serve, useServerSession } from "../../tests/commands";
import { clearSourceChanges, loadSource, refreshSource, sourceChanges } from "./source";
import type { SourceInfo } from "./types";

useServerSession();

const text = (lines: string[]): SourceInfo => ({
  path: "src/A.cs",
  first_line: 1,
  last_line: lines.length,
  available: true,
  lines,
  truncated: false,
});

describe("refreshSource", () => {
  it("keeps the marks of a scan when a second signal of the same scan finds nothing new", async () => {
    let now = text(["a", "b"]);
    serve({ "explorer.source": () => answer(now) });
    await loadSource(1, 5);
    now = text(["a", "B"]);
    await refreshSource(1, 5);
    expect(sourceChanges()?.lines.size).toBe(1);
    await refreshSource(1, 5);
    expect(sourceChanges()?.lines.size).toBe(1);
    clearSourceChanges();
    expect(sourceChanges()).toBeNull();
  });
});
