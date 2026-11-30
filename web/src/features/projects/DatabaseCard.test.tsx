import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { useServerSession } from "../../tests/commands";
import { projectRow } from "../../tests/projectRow";
import { DatabaseCard } from "./DatabaseCard";
import type { ProjectRow } from "./types";

useServerSession();

/** The row of a project with a database file in the given state. */
function withFile(state: string, running: boolean): ProjectRow {
  return {
    ...projectRow({ id: 3, running }),
    database: { path: "/data/projects/3.db", size_bytes: 4096, state },
  } as ProjectRow;
}

const breakdown = () => screen.getByRole("button", { name: "Show storage usage" });

describe("the button that shows the breakdown of the file", () => {
  it("is on, with its purpose as tooltip, when the file is there and no scan runs", () => {
    render(() => <DatabaseCard row={withFile("ok", false)} />);
    expect(breakdown()).toBeEnabled();
    expect(breakdown()).toHaveAttribute("title", expect.stringMatching(/room every table/));
  });

  it("is off while a scan runs, and the tooltip says why", () => {
    render(() => <DatabaseCard row={withFile("ok", true)} />);
    expect(breakdown()).toBeDisabled();
    expect(breakdown()).toHaveAttribute("title", expect.stringMatching(/while a scan runs/));
  });

  it("is off when the file is missing, and the tooltip says why", () => {
    render(() => <DatabaseCard row={withFile("missing", false)} />);
    expect(breakdown()).toBeDisabled();
    expect(breakdown()).toHaveAttribute(
      "title",
      expect.stringMatching(/missing or cannot be read/),
    );
  });
});
