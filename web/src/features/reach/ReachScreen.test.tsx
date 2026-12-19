import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@solidjs/testing-library";

const fakes = vi.hoisted(() => ({ rows: vi.fn() }));

vi.mock("../projects/projects", () => ({ projects: fakes.rows }));

import { openProject } from "../../shared/project/active";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import type { ProjectRow } from "../projects/types";
import { ReachScreen } from "./ReachScreen";
import type { ReachRow } from "./types";

const SCAN = { snapshot: 5, created: 1_800_000_000, mode: "full" } as const;

const PROJECT: ProjectRow = {
  id: 1,
  name: "shop",
  kind: "folder",
  location: "/work/shop",
  branch: null,
  commit: null,
  scan: { ...SCAN, files: 3, symbols: 9, references: 4 },
  types: 4,
  loc: 120,
  languages: [
    { language: "csharp", loc: 90, files: 2, symbols: 5, parse_micros: null, tier: "full" },
    { language: "python", loc: 30, files: 1, symbols: 2, parse_micros: null, tier: "full" },
  ],
  running: false,
};

function rowOf(id: number, name: string, reach: ReachRow["reach"], usages: number): ReachRow {
  return {
    id,
    name,
    qualified_name: `Shop.${name}`,
    kind: "function",
    path: `src/${name}.cs`,
    language: "csharp",
    visibility: "public",
    usages,
    reach,
    distance: reach === "not_reached" ? null : 3,
    checked: true,
  };
}

const ROWS = [
  rowOf(11, "Hidden", "not_reached", 2),
  rowOf(12, "Far", "indirect", 5),
  rowOf(13, "Spare", "not_reached", 9),
];
const TOTALS = {
  symbols: 10,
  direct: 5,
  indirect: 1,
  not_reached: 4,
  not_reached_public: 2,
  tests: 3,
};

useServerSession();

function names(): string[] {
  return screen
    .getAllByRole("row")
    .slice(1)
    .map((row) => row.querySelectorAll("td")[0]?.textContent ?? "");
}

beforeEach(() => {
  fakes.rows.mockReturnValue([PROJECT]);
  openProject(PROJECT.id);
  serve({
    "tests.untested": () => answer({ snapshot: 5, totals: TOTALS, matching: 3, rows: ROWS }),
    "tests.for_symbol": () =>
      answer({
        total: 1,
        reach: "indirect",
        tests: [
          {
            id: 40,
            qualified_name: "ShopTests.Buys",
            path: "tests/ShopTests.cs",
            distance: 3,
            checked: false,
            first_step: "Shop.Cart.Add",
          },
        ],
      }),
  });
});

describe("the screen tests and code", () => {
  it("shows the shares, the rows and the note that this is no line coverage", async () => {
    render(() => <ReachScreen />);
    await screen.findByText("Hidden");
    expect(screen.getByText("60 %")).toBeTruthy();
    expect(names()).toEqual(["Hidden", "Far", "Spare"]);
    expect(screen.getByText(/not line coverage/)).toBeTruthy();
  });

  it("shows the qualified path in a column of its own, not as a tooltip of the name", async () => {
    render(() => <ReachScreen />);
    await screen.findByText("Hidden");
    const first = screen.getAllByRole("row")[1];
    const cells = first?.querySelectorAll("td");
    expect(cells?.[1]?.textContent).toBe("Shop");
    expect(cells?.[0]?.hasAttribute("title")).toBe(false);
  });

  it("asks the server to sort, so the sort holds for the whole list", async () => {
    render(() => <ReachScreen />);
    await screen.findByText("Hidden");
    fireEvent.click(screen.getByRole("button", { name: /State/ }));
    await vi.waitFor(() => {
      const sorts = fetchMock.mock.calls
        .filter(([path]) => String(path).endsWith("tests.untested"))
        .map(([, init]) => JSON.parse(init.body).sort);
      expect(sorts.at(-1)).toEqual({ column: "state", descending: false });
    });
  });

  it("says when the count of the reach failed", async () => {
    serve({
      "tests.untested": () =>
        answer({ snapshot: 5, count_failed: true, totals: TOTALS, matching: 3, rows: ROWS }),
    });
    render(() => <ReachScreen />);
    expect(await screen.findByText(/count of the reach failed/)).toBeTruthy();
  });

  it("says when the reach was not counted", async () => {
    serve({
      "tests.untested": () =>
        answer({ snapshot: 5, not_counted: true, totals: TOTALS, matching: 3, rows: ROWS }),
    });
    render(() => <ReachScreen />);
    expect(await screen.findByText(/was not counted/)).toBeTruthy();
  });

  it("asks again with the chosen filter", async () => {
    render(() => <ReachScreen />);
    await screen.findByText("Hidden");
    fireEvent.change(screen.getByLabelText("Show"), { target: { value: "not_reached" } });
    await vi.waitFor(() => {
      const bodies = fetchMock.mock.calls
        .filter(([path]) => String(path).endsWith("tests.untested"))
        .map(([, init]) => JSON.parse(init.body).filter);
      expect(bodies).toEqual(["needs_test", "not_reached"]);
    });
  });

  it("cuts the list to one language of the project", async () => {
    render(() => <ReachScreen />);
    await screen.findByText("Hidden");
    fireEvent.change(screen.getByLabelText("Language"), { target: { value: "python" } });
    await vi.waitFor(() => {
      const languages = fetchMock.mock.calls
        .filter(([path]) => String(path).endsWith("tests.untested"))
        .map(([, init]) => JSON.parse(init.body).language);
      expect(languages).toEqual([undefined, "python"]);
    });
  });

  it("lists the tests of a picked symbol with their first step", async () => {
    render(() => <ReachScreen />);
    await screen.findByText("Far");
    fireEvent.click(screen.getByText("src/Far.cs"));
    await screen.findByText("Buys");
    expect(screen.getByText(/through Add/)).toBeTruthy();
    expect(bodyOf("tests.for_symbol")["symbol"]).toBe(12);
  });
});
