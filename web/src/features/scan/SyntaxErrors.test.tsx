import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { clearJump } from "../change/jump";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import type { ProjectRow } from "../projects/types";
import { SyntaxErrors } from "./SyntaxErrors";
import { sortSyntaxFiles } from "./syntaxOrder";
import type { SyntaxErrorFile } from "./types";

/** A project with one scan, as `projects.list` sends it. */
function rowOf(snapshot: number): ProjectRow {
  const scan = { snapshot, created: 1_800_000_000, mode: "full" as const };
  return {
    id: 1,
    name: "shop",
    kind: "folder",
    location: "/work/shop",
    branch: null,
    commit: null,
    scan: { ...scan, files: 3, symbols: 9, references: 4 },
    types: 4,
    loc: 120,
    languages: [],
    running: false,
  };
}

const ROW = rowOf(5);

const FILES: SyntaxErrorFile[] = [
  { path: "src/B.cs", language: "csharp", loc: 40, symbol: { name: "Shop.B", kind: "class" } },
  { path: "src/A.cs", language: "csharp", loc: 120, symbol: null },
  { path: "lib/C.py", language: "python", loc: 7, symbol: { name: "c.run", kind: "function" } },
];

function paths(): string[] {
  return screen
    .getAllByRole("row")
    .slice(1)
    .map((row) => row.querySelector("td")?.textContent ?? "");
}

useServerSession();

beforeEach(() => {
  clearJump();
  serve({
    "scans.syntax_errors": () => answer({ files: FILES }),
    "explorer.locate": () => answer({ symbol: null }),
  });
});

describe("the files with syntax errors", () => {
  it("are listed by path and sort by a column when its head is pressed", async () => {
    render(() => <SyntaxErrors row={ROW} />);
    await screen.findByText("Files with syntax errors · 3");
    expect(paths()).toEqual(["lib/C.py", "src/A.cs", "src/B.cs"]);
    fireEvent.click(screen.getByRole("button", { name: /Lines/ }));
    expect(paths()).toEqual(["src/A.cs", "src/B.cs", "lib/C.py"]);
    fireEvent.click(screen.getByRole("button", { name: /Lines/ }));
    expect(paths()).toEqual(["lib/C.py", "src/B.cs", "src/A.cs"]);
  });

  it("have a handle for the width of every column", async () => {
    render(() => <SyntaxErrors row={ROW} />);
    await screen.findByText("Files with syntax errors · 3");
    expect(screen.getAllByRole("separator").length).toBeGreaterThanOrEqual(4);
  });

  it("show the first symbol in the explorer, and are off for a file without one", async () => {
    render(() => <SyntaxErrors row={ROW} />);
    await screen.findByText("Files with syntax errors · 3");
    const off = screen.getByTitle(/found no symbol/);
    expect((off as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: "Shop.B" }));
    await waitFor(() => {
      const calls = fetchMock.mock.calls.filter(([path]) =>
        String(path).endsWith("explorer.locate"),
      );
      expect(calls).toHaveLength(1);
      expect(String((calls[0]?.[1] as RequestInit).body)).toContain("Shop.B");
    });
    await screen.findByText(/does not (exist|have)|not in the last scan|no longer/i);
  });

  it("show nothing if there is no such file", async () => {
    serve({ "scans.syntax_errors": () => answer({ files: [] }) });
    const { container } = render(() => <SyntaxErrors row={ROW} />);
    await waitFor(() => expect(fetchMock).toHaveBeenCalled());
    expect(container.textContent).toBe("");
  });
});

describe("a list that cannot be read", () => {
  it("is said with its code, not left out silently", async () => {
    serve({ "scans.syntax_errors": () => answer({ code: "PRJ-201" }, 404) });
    render(() => <SyntaxErrors row={ROW} />);
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.queryByText(/Files with syntax errors/)).toBeNull();
  });
});

describe("sortSyntaxFiles", () => {
  it("puts a file without a symbol last in either direction", () => {
    const up = sortSyntaxFiles(FILES, "en", { column: "symbol", direction: "ascending" });
    const down = sortSyntaxFiles(FILES, "en", { column: "symbol", direction: "descending" });
    expect(up.at(-1)?.path).toBe("src/A.cs");
    expect(down.at(-1)?.path).toBe("src/A.cs");
  });
});
