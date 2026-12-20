import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { useServerSession } from "../../tests/commands";
import { projectRow } from "../../tests/projectRow";
import { PlacesCard } from "./PlacesCard";
import type { ProjectRow } from "./types";

useServerSession();

const PLACES = {
  clone: { path: "/data/git/9f3a7c21", present: true },
  project_file: { path: "/data/project-files/4", present: false },
};

function gitRow(): ProjectRow {
  return projectRow({ kind: "git", local_places: PLACES });
}

describe("the card with the places of a Git project", () => {
  it("names the clone and the local project file with their paths", () => {
    render(() => <PlacesCard row={gitRow()} />);
    expect(screen.getByText("/data/git/9f3a7c21")).toBeInTheDocument();
    expect(screen.getByText("/data/project-files/4")).toBeInTheDocument();
  });

  it("marks only the place that is not there yet", () => {
    render(() => <PlacesCard row={gitRow()} />);
    expect(screen.getAllByText("not there yet")).toHaveLength(1);
  });

  it("has a button per place that copies its path", () => {
    render(() => <PlacesCard row={gitRow()} />);
    expect(screen.getByRole("button", { name: "Copy the path of the clone" })).toBeEnabled();
    expect(
      screen.getByRole("button", { name: "Copy the path of the local project file" }),
    ).toBeEnabled();
  });

  it("is not shown for a folder project", () => {
    render(() => <PlacesCard row={projectRow()} />);
    expect(screen.queryByRole("region")).toBeNull();
  });
});
