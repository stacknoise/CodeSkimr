import { render, screen } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { closeProject, openProject } from "../../shared/project/active";
import { answer, callsOf, serve, useServerSession } from "../../tests/commands";
import { chooseWork, resetWorkPage } from "./page";
import { resetWorks } from "./store";
import { WorkPage } from "./WorkPage";

useServerSession();

const symbol = (id: number, name: string) => ({
  id,
  kind: "method",
  qualified_name: name,
  signature: null,
  visibility: null,
  path: `src/${name}.cs`,
});
const listed = (items: unknown[]) => ({ total: items.length, is_cut: false, items });

const CHANGES = {
  added: listed([symbol(1, "Sample.Fresh")]),
  changed: listed([]),
  removed: listed([symbol(3, "Sample.Gone")]),
  moved: listed([]),
  layers: { new_violations: [], new_cycles: [] },
};

beforeEach(() => {
  resetWorks();
  resetWorkPage();
  openProject(1);
});

afterEach(() => closeProject(1));

describe("the page of a work", () => {
  it("asks for the changes of the chosen work and lists its symbols", async () => {
    serve({
      "work.list": () => answer({ enabled: true, follow: true, works: [] }),
      "work.changes": () => answer(CHANGES),
    });
    chooseWork(7);
    render(() => <WorkPage />);
    expect(await screen.findByText("Sample.Fresh")).toBeTruthy();
    expect(screen.getByText("Sample.Gone")).toBeTruthy();
    expect(callsOf("work.changes")[0]).toEqual({ project: 1, work: 7 });
  });

  it("says that there is nothing to compare yet instead of failing", async () => {
    serve({
      "work.list": () => answer({ enabled: true, follow: true, works: [] }),
      "work.changes": () => answer({ code: "CMP-201" }, 404),
    });
    chooseWork(7);
    render(() => <WorkPage />);
    expect(await screen.findByText("Nothing to compare yet")).toBeTruthy();
  });

  it("points back to the list when no work was chosen", () => {
    serve({ "work.list": () => answer({ enabled: true, follow: true, works: [] }) });
    render(() => <WorkPage />);
    expect(screen.getByText(/No work chosen/)).toBeTruthy();
  });
});
