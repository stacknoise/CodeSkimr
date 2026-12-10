import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";

const fakes = vi.hoisted(() => ({ rows: vi.fn(), config: vi.fn(), open: vi.fn() }));

vi.mock("../projects/projects", () => ({ projects: fakes.rows }));
vi.mock("../../shared/settings/ui-config", () => ({ uiConfig: fakes.config }));
vi.mock("../explorer/editor", async (original) => ({
  ...(await original<object>()),
  openPlaceInEditor: fakes.open,
}));

import { pendingFocus } from "../../shared/navigation/navigation";
import { openProject } from "../../shared/project/active";
import { clearJump } from "../change/jump";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import type { ProjectRow } from "../projects/types";
import type { SyntaxErrorFile } from "../scan/types";
import { SyntaxErrorsScreen } from "./SyntaxErrorsScreen";
import { sortSyntaxFiles } from "./syntaxOrder";

const SETTINGS = {
  editor: { url_template: "vscode://file/{path}:{line}", allowed_schemes: ["vscode"] },
  default_theme: "petrol",
};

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

const FILES: SyntaxErrorFile[] = [
  {
    path: "src/B.cs",
    language: "csharp",
    loc: 40,
    test: false,
    symbol: { id: 11, name: "Shop.B", kind: "class" },
    problems: [
      { kind: "missing", line: 4, column: 14, detail: ";", snippet: "    int total = 1" },
      { kind: "unexpected", line: 9, column: 3, detail: "}}", snippet: "  }}" },
    ],
  },
  { path: "src/A.cs", language: "csharp", loc: 120, test: false, symbol: null, problems: [] },
  {
    path: "lib/C.py",
    language: "python",
    loc: 7,
    test: false,
    symbol: { id: 12, name: "c.run", kind: "function" },
    problems: [{ kind: "unexpected", line: 2, column: 1, detail: "def (", snippet: "def (" }],
  },
  {
    path: "tests/fixtures/broken.rs",
    language: "rust",
    loc: 3,
    test: true,
    symbol: { id: 13, name: "broken", kind: "function" },
    problems: [],
  },
];

function paths(): string[] {
  return screen
    .getAllByRole("row")
    .slice(1)
    .map((row) => row.querySelectorAll("td")[1]?.textContent ?? "");
}

useServerSession();

function show(row: ProjectRow = rowOf(5)): void {
  fakes.rows.mockReturnValue([row]);
  openProject(row.id);
}

beforeEach(() => {
  clearJump();
  fakes.config.mockReturnValue(SETTINGS);
  fakes.open.mockClear();
  show();
  serve({
    "scans.syntax_errors": () => answer({ files: FILES }),
  });
});

describe("the files with syntax errors", () => {
  it("are listed by path and sort by a column when its head is pressed", async () => {
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    expect(paths()).toEqual(["lib/C.py", "src/A.cs", "src/B.cs"]);
    fireEvent.click(screen.getByRole("button", { name: /Lines/ }));
    expect(paths()).toEqual(["src/A.cs", "src/B.cs", "lib/C.py"]);
    fireEvent.click(screen.getByRole("button", { name: /Lines/ }));
    expect(paths()).toEqual(["lib/C.py", "src/B.cs", "src/A.cs"]);
  });

  it("say what the problem is with its line, and show the line of code", async () => {
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    expect(screen.getByText("Expected `;`")).toBeTruthy();
    expect(screen.getByText("Unexpected `def (`")).toBeTruthy();
    expect(document.querySelector('td[title="    int total = 1"]')).not.toBeNull();
  });

  it("show the other problems of a file when its button is pressed", async () => {
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    expect(screen.queryByText("Unexpected `}}`")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "+1" }));
    expect(screen.getByText("Unexpected `}}`")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Fewer" }));
    expect(screen.queryByText("Unexpected `}}`")).toBeNull();
  });

  it("sort by the line of the first problem, files without a place last", async () => {
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    fireEvent.click(screen.getByRole("button", { name: /^Line$/ }));
    expect(paths()).toEqual(["src/B.cs", "lib/C.py", "src/A.cs"]);
    fireEvent.click(screen.getByRole("button", { name: /^Line$/ }));
    expect(paths()).toEqual(["lib/C.py", "src/B.cs", "src/A.cs"]);
  });

  it("have a handle for the width of every column", async () => {
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    expect(screen.getAllByRole("separator").length).toBeGreaterThanOrEqual(4);
  });

  it("name the column of buttons Actions", async () => {
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    expect(screen.getByRole("columnheader", { name: "Actions" })).toBeTruthy();
  });

  it("show the first symbol in the explorer by its id, and are off for a file without one", async () => {
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    const off = screen.getByTitle(/found no symbol/);
    expect((off as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getByRole("button", { name: "B" }).closest("td")?.title).toBe("Shop.B");
    fireEvent.click(screen.getByRole("button", { name: "B" }));
    await waitFor(() =>
      expect(pendingFocus()).toEqual({ type: 11, member: null, kind: null, line: 4 }),
    );
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("explorer.locate"))).toBe(
      false,
    );
  });

  it("show a function by its id as well, and say with its code what the explorer refuses", async () => {
    serve({
      "scans.syntax_errors": () => answer({ files: FILES }),
      "explorer.symbol": () => answer({ code: "MCP-202" }, 404),
    });
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    fireEvent.click(screen.getByRole("button", { name: "run" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("MCP-202");
  });

  it("hide the files of test folders at first, and show them on request", async () => {
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    expect(screen.queryByText("tests/fixtures/broken.rs")).toBeNull();
    fireEvent.click(screen.getByRole("switch", { name: /Hide files in test folders \(1\)/ }));
    await screen.findByText("Files with syntax errors · 4");
    expect(screen.getByText("tests/fixtures/broken.rs")).toBeTruthy();
  });

  it("say that only test files are hidden when nothing else is left", async () => {
    serve({ "scans.syntax_errors": () => answer({ files: [FILES[3]] }) });
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText(/lie in test folders and are hidden/);
    expect(screen.queryByRole("region")).toBeNull();
  });

  it("say so if there is no such file", async () => {
    serve({ "scans.syntax_errors": () => answer({ files: [] }) });
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText(/read no file with syntax errors/);
    expect(screen.queryByRole("region")).toBeNull();
  });

  it("are off while a scan runs, with the reason as tooltip", async () => {
    show({ ...rowOf(5), running: true });
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    const button = screen.getByRole("button", { name: "B" }) as HTMLButtonElement;
    expect(button.disabled).toBe(true);
    expect(button.title).toMatch(/scan is running/);
  });

  it("open in the editor of the settings at the line of the first problem, or the first line", async () => {
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    fireEvent.click(screen.getAllByRole("button", { name: "Open" })[1] as HTMLElement);
    expect(fakes.open).toHaveBeenCalledWith(1, "src/A.cs", 1);
    fireEvent.click(screen.getAllByRole("button", { name: "Open" })[2] as HTMLElement);
    expect(fakes.open).toHaveBeenCalledWith(1, "src/B.cs", 4);
  });

  it("have the editor button off without an editor, and say why", async () => {
    fakes.config.mockReturnValue(null);
    render(() => <SyntaxErrorsScreen />);
    await screen.findByText("Files with syntax errors · 3");
    const button = screen.getAllByRole("button", { name: "Open" })[0] as HTMLButtonElement;
    expect(button.disabled).toBe(true);
    expect(button.title).toMatch(/editor of the settings/);
  });
});

describe("a list that cannot be read", () => {
  it("is said with its code, not left out silently", async () => {
    serve({ "scans.syntax_errors": () => answer({ code: "PRJ-201" }, 404) });
    render(() => <SyntaxErrorsScreen />);
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.queryByRole("region")).toBeNull();
  });
});

describe("sortSyntaxFiles", () => {
  it("sorts the symbol by the name that is shown, not by its owner", () => {
    const named = (path: string, name: string): SyntaxErrorFile => ({
      path,
      language: "csharp",
      loc: 1,
      test: false,
      symbol: { id: 1, name, kind: "method" },
      problems: [],
    });
    const files = [
      named("a.cs", "Zed.Alpha"),
      named("b.cs", "Abe.Omega"),
      named("c.cs", "Mid.Beta"),
    ];
    const sorted = sortSyntaxFiles(files, "en", { column: "symbol", direction: "ascending" });
    expect(sorted.map((file) => file.symbol?.name)).toEqual(["Zed.Alpha", "Mid.Beta", "Abe.Omega"]);
  });

  it("puts a file without a symbol last in either direction", () => {
    const up = sortSyntaxFiles(FILES, "en", { column: "symbol", direction: "ascending" });
    const down = sortSyntaxFiles(FILES, "en", { column: "symbol", direction: "descending" });
    expect(up.at(-1)?.path).toBe("src/A.cs");
    expect(down.at(-1)?.path).toBe("src/A.cs");
  });
});
