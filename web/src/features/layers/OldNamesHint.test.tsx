import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { answer, fetchMock, useServerSession } from "../../tests/commands";
import { PROJECT_ROW } from "../../tests/project-row";
import { refreshProjects } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import { OldNamesHint } from "./OldNamesHint";

useServerSession();

beforeEach(() => setLanguage("en"));

/** A server that lists `row` and answers a scan. */
function serve(row: ProjectRow) {
  fetchMock.mockImplementation((path: string) =>
    Promise.resolve(
      path.endsWith("projects.list")
        ? answer([row])
        : answer({ project: 1, snapshot: 2, files: 1, symbols: 1, references: 0, seconds: 0.1 }),
    ),
  );
}

describe("OldNamesHint", () => {
  it("offers the full scan when the names come from other naming rules", async () => {
    serve({ ...PROJECT_ROW, scan_advice: "full_scan" });
    await refreshProjects();
    render(() => <OldNamesHint project={1} />);
    fireEvent.click(await screen.findByRole("button", { name: "Run a full scan" }));
    await waitFor(() => {
      const calls = fetchMock.mock.calls.filter(([path]) =>
        String(path).endsWith("projects.rescan"),
      );
      expect(JSON.parse(String(calls[0]?.[1]?.body))).toMatchObject({ project: 1, full: true });
    });
  });

  it("stays away when the names are current or a scan runs", async () => {
    serve({ ...PROJECT_ROW, scan_advice: null });
    await refreshProjects();
    const first = render(() => <OldNamesHint project={1} />);
    expect(screen.queryByRole("note")).toBeNull();
    first.unmount();
    serve({ ...PROJECT_ROW, scan_advice: "full_scan", running: true });
    await refreshProjects();
    render(() => <OldNamesHint project={1} />);
    expect(screen.queryByRole("note")).toBeNull();
  });
});
