import { createRoot } from "solid-js";
import { afterEach, describe, expect, it, vi } from "vitest";
import { noteLevel2Finished, resetLevel2Runs } from "../projects/level2run";
import type { ProjectRow } from "../projects/types";
import { createProjectList } from "./listSource";

const run = vi.hoisted(() => vi.fn());
vi.mock("../../shared/api/commands", () => ({ runCommand: run }));

const PROJECT = 7;
const COMMAND = "snapshots.list";
const ROW = { id: PROJECT, running: false, scan: null } as unknown as ProjectRow;
const DONE = { checked: 1, skipped: 0, failed: 0 };

afterEach(() => {
  run.mockReset();
  resetLevel2Runs();
});

describe("the lists of the tab Scan", () => {
  it("are read again when a pass of level 2 ended, which counts the snapshot again", async () => {
    run.mockResolvedValue({});
    await createRoot(async (dispose) => {
      createProjectList(() => ROW, COMMAND);
      await Promise.resolve();
      expect(run).toHaveBeenCalledTimes(1);
      noteLevel2Finished(PROJECT, DONE);
      await Promise.resolve();
      expect(run).toHaveBeenCalledTimes(2);
      dispose();
    });
  });
});
