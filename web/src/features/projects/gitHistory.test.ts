import { waitFor } from "@solidjs/testing-library";
import { createRoot, createSignal } from "solid-js";
import { describe, expect, it } from "vitest";
import { answer, fetchMock, useServerSession } from "../../tests/commands";
import { refreshJobs, resetJobs } from "../scan/jobs";
import { createGitHistory } from "./gitHistory";

const STATE = {
  enabled: true,
  depth_months: 12,
  display: "name",
  names_in_exports: false,
  authors: 1,
};

useServerSession();

describe("the state of the Git history", () => {
  it("shows only the answer of the project that is shown", async () => {
    const replies = new Map<number, (response: Response) => void>();
    fetchMock.mockImplementation((_path: string, init: RequestInit) => {
      const project = (JSON.parse(init.body as string) as { project: number }).project;
      return new Promise((reply) => replies.set(project, reply));
    });
    const [project, setProject] = createSignal(1);
    const git = createRoot(() => createGitHistory(project));
    await waitFor(() => expect(replies.has(1)).toBe(true));
    setProject(2);
    await waitFor(() => expect(replies.has(2)).toBe(true));
    replies.get(2)?.(answer({ ...STATE, commits: 2 }));
    await waitFor(() => expect(git.data()?.commits).toBe(2));
    // The slow answer of the project that was left must not replace it.
    replies.get(1)?.(answer({ ...STATE, commits: 1 }));
    await new Promise((resolve) => setTimeout(resolve));
    expect(git.data()?.commits).toBe(2);
  });

  it("reads the numbers again when a reading of the history ends", async () => {
    let commits = 0;
    let running = false;
    fetchMock.mockImplementation((path: string) => {
      if (path.endsWith("git_history.get")) {
        return Promise.resolve(answer({ ...STATE, commits }));
      }
      const job = { id: "s1", kind: "git_import", project: 1, status: "running" };
      return Promise.resolve(answer({ jobs: running ? [job] : [] }));
    });
    resetJobs();
    const git = createRoot(() => createGitHistory(() => 1));
    await waitFor(() => expect(git.data()?.commits).toBe(0));
    running = true;
    await refreshJobs();
    commits = 4;
    running = false;
    await refreshJobs();
    await waitFor(() => expect(git.data()?.commits).toBe(4));
  });
});
