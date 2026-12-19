import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";

const fakes = vi.hoisted(() => ({ rows: vi.fn() }));

vi.mock("../projects/projects", () => ({ projects: fakes.rows }));

import { setLanguage } from "../../shared/i18n/i18n";
import { pendingFocus } from "../../shared/navigation/navigation";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import type { ProjectRow } from "../projects/types";
import { filterPlaces } from "./patterns";
import { PatternPlacesScreen } from "./PatternPlacesScreen";
import { PatternsScreen } from "./PatternsScreen";
import type { PatternPlace, PatternsAnswer } from "./types";

function rowOf(scanned: boolean): ProjectRow {
  const scan = scanned
    ? {
        snapshot: 5,
        created: 1_800_000_000,
        mode: "full" as const,
        files: 3,
        symbols: 9,
        references: 4,
      }
    : null;
  return {
    id: 1,
    name: "shop",
    kind: "folder",
    location: "/work/shop",
    branch: null,
    commit: null,
    scan,
    types: 4,
    loc: 120,
    languages: [
      { language: "typescript", files: 2, loc: 50, symbols: 9, parse_micros: null, tier: "full" },
    ],
    running: false,
  };
}

function place(over: Partial<PatternPlace>): PatternPlace {
  return {
    pattern: "observer",
    role: "holder",
    symbol: 4,
    qualified_name: "Shop.EventBus",
    kind: "class",
    path: "src/bus.ts",
    certainty: "probable",
    experimental: false,
    group: 1,
    ...over,
  };
}

const PLACES: PatternPlace[] = [
  place({}),
  place({
    role: "base",
    symbol: 1,
    qualified_name: "Shop.OrderObserver",
    kind: "interface",
    certainty: "certain",
  }),
  place({
    pattern: "singleton",
    role: "instance",
    symbol: 7,
    qualified_name: "Shop.Settings",
    path: "src/settings.ts",
    experimental: true,
    group: 7,
  }),
];

const FOUND: PatternsAnswer = {
  snapshot: 5,
  places: PLACES,
  truncated: false,
  left_out: 0,
  not_judged: ["abap"],
};

useServerSession();

beforeEach(() => {
  setLanguage("en");
  filterPlaces("");
  fakes.rows.mockReturnValue([rowOf(true)]);
  openProject(1);
  serve({ "patterns.find": () => answer(FOUND) });
});

describe("the page Patterns in the project", () => {
  it("says that the project has to be scanned first", () => {
    fakes.rows.mockReturnValue([rowOf(false)]);
    render(() => <PatternPlacesScreen />);
    expect(screen.getByText(/Scan the project first/)).toBeInTheDocument();
  });

  it("is a page of its own: the catalogue has no tabs any more", () => {
    render(() => <PatternsScreen />);
    expect(screen.queryByRole("tab", { name: "Patterns in the project" })).toBeNull();
    expect(screen.getByRole("button", { name: "Observer" })).toBeInTheDocument();
  });

  it("lists the places, filters by pattern and shows the roles of a picked place", async () => {
    render(() => <PatternPlacesScreen />);
    await screen.findByText("3 places");
    expect(screen.getByText(/Not judged for these languages: abap/)).toBeInTheDocument();
    fireEvent.change(screen.getByRole("combobox", { name: /Pattern/ }), {
      target: { value: "singleton" },
    });
    expect(screen.getByText("One place")).toBeInTheDocument();
    fireEvent.change(screen.getByRole("combobox", { name: /Pattern/ }), { target: { value: "" } });
    fireEvent.click(screen.getAllByRole("button", { name: "Observer" })[0] as HTMLElement);
    const panel = screen.getByRole("complementary", { name: "Roles in this place" });
    expect(within(panel).getByText("OrderObserver")).toBeInTheDocument();
    expect(within(panel).getByText("EventBus")).toBeInTheDocument();
  });

  it("asks for the places of one language", async () => {
    render(() => <PatternPlacesScreen />);
    await screen.findByText("3 places");
    fireEvent.change(screen.getByLabelText("Language"), { target: { value: "typescript" } });
    await vi.waitFor(() => {
      const languages = fetchMock.mock.calls
        .filter(([path]) => String(path).endsWith("patterns.find"))
        .map(([, init]) => JSON.parse(init.body).language);
      expect(languages.at(-1)).toBe("typescript");
    });
  });

  it("marks the places of a pattern that is not measured yet as experimental", async () => {
    render(() => <PatternPlacesScreen />);
    await screen.findByText("3 places");
    expect(screen.getAllByText("experimental")).toHaveLength(1);
  });

  it("shows a symbol in the explorer by its id, and nowhere else", async () => {
    render(() => <PatternPlacesScreen />);
    await screen.findByText("3 places");
    fireEvent.click(screen.getByRole("button", { name: "Settings" }));
    await waitFor(() => expect(pendingFocus()).toEqual({ type: 7, member: null, kind: null }));
  });

  it("sorts by a column when its head is pressed", async () => {
    render(() => <PatternPlacesScreen />);
    await screen.findByText("3 places");
    fireEvent.click(screen.getByRole("button", { name: /^File/ }));
    const paths = screen
      .getAllByRole("row")
      .slice(1)
      .map((row) => row.querySelectorAll("td")[2]?.textContent);
    expect(paths).toEqual(["src/bus.ts", "src/bus.ts", "src/settings.ts"]);
  });

  it("asks the server to sort before it cuts, only when the answer was cut", async () => {
    serve({ "patterns.find": () => answer({ ...FOUND, truncated: true, left_out: 5 }) });
    render(() => <PatternPlacesScreen />);
    await screen.findByText("3 places");
    fireEvent.click(screen.getByRole("button", { name: /^File/ }));
    await waitFor(() => {
      const bodies = fetchMock.mock.calls.map(([, init]) => JSON.parse(String(init.body)));
      expect(bodies.at(-1)?.sort).toEqual({ column: "path", descending: false });
    });
    expect(JSON.parse(String(fetchMock.mock.calls[0]?.[1].body)).sort).toBeUndefined();
  });
});
