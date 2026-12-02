import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";

const fakes = vi.hoisted(() => ({ rows: vi.fn() }));

vi.mock("../projects/projects", () => ({ projects: fakes.rows }));

import { setLanguage } from "../../shared/i18n/i18n";
import { pendingFocus } from "../../shared/navigation/navigation";
import { openProject } from "../../shared/project/active";
import { answer, serve, useServerSession } from "../../tests/commands";
import type { ProjectRow } from "../projects/types";
import { filterPlaces, showTab } from "./patterns";
import { PatternsScreen } from "./PatternsScreen";
import type { PatternPlace, PatternsAnswer } from "./types";
import { TAB } from "./consts";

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
    languages: [],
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
  showTab(TAB.catalogue);
  filterPlaces("");
  fakes.rows.mockReturnValue([rowOf(true)]);
  openProject(1);
  serve({ "patterns.find": () => answer(FOUND) });
});

describe("the tab Patterns in the project", () => {
  it("is greyed out with the reason while no project is open, and the catalogue still works", () => {
    fakes.rows.mockReturnValue([]);
    openProject(null as unknown as number);
    render(() => <PatternsScreen />);
    const tab = screen.getByRole("tab", { name: "Patterns in the project" });
    expect(tab).toHaveAttribute("aria-disabled", "true");
    expect(tab.getAttribute("title")).toMatch(/Choose a project/);
    fireEvent.click(tab);
    expect(screen.getByRole("button", { name: "Observer" })).toBeInTheDocument();
  });

  it("says that the project has to be scanned first", () => {
    fakes.rows.mockReturnValue([rowOf(false)]);
    render(() => <PatternsScreen />);
    expect(
      screen.getByRole("tab", { name: "Patterns in the project" }).getAttribute("title"),
    ).toMatch(/Scan the project first/);
  });

  it("lists the places, filters by pattern and shows the roles of a picked place", async () => {
    render(() => <PatternsScreen />);
    fireEvent.click(screen.getByRole("tab", { name: "Patterns in the project" }));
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

  it("marks the places of a pattern that is not measured yet as experimental", async () => {
    render(() => <PatternsScreen />);
    fireEvent.click(screen.getByRole("tab", { name: "Patterns in the project" }));
    await screen.findByText("3 places");
    expect(screen.getAllByText("experimental")).toHaveLength(1);
  });

  it("shows a symbol in the explorer by its id, and nowhere else", async () => {
    render(() => <PatternsScreen />);
    fireEvent.click(screen.getByRole("tab", { name: "Patterns in the project" }));
    await screen.findByText("3 places");
    fireEvent.click(screen.getByRole("button", { name: "Settings" }));
    await waitFor(() => expect(pendingFocus()).toEqual({ type: 7, member: null, kind: null }));
  });

  it("sorts by a column when its head is pressed", async () => {
    render(() => <PatternsScreen />);
    fireEvent.click(screen.getByRole("tab", { name: "Patterns in the project" }));
    await screen.findByText("3 places");
    fireEvent.click(screen.getByRole("button", { name: /^Path/ }));
    const paths = screen
      .getAllByRole("row")
      .slice(1)
      .map((row) => row.querySelectorAll("td")[2]?.textContent);
    expect(paths).toEqual(["src/bus.ts", "src/bus.ts", "src/settings.ts"]);
  });
});
