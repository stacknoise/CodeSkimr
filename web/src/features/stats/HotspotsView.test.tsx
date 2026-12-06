import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { pendingFocus } from "../../shared/navigation/navigation";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { PROJECT_ROW } from "../../tests/project-row";
import { resetStats } from "./stats";
import { StatsScreen } from "./StatsScreen";
import { bubbles, changeMarks, hotScale, hotTicks, seriesPoints } from "./hotGeometry";
import type { HotFile, HotspotsAnswer, Overview } from "./types";

function file(rank: number, path: string, patch: Partial<HotFile> = {}): HotFile {
  return {
    path,
    changes: 10,
    complexity: 8,
    complexity_before: 6,
    trend: "worse",
    loc: 100,
    first_type: rank,
    hot: false,
    rank,
    ...patch,
  };
}

const HOT = file(1, "src/shop/OrderService.cs", { changes: 25, complexity: 34, hot: true });
const ANSWER: HotspotsAnswer = {
  scans: 30,
  enough: true,
  min_scans: 5,
  change_limit: 6,
  complexity_limit: 10,
  files: [HOT, file(2, "src/shop/Cart.cs", { changes: 2, complexity: 3, trend: null })],
  total: 2,
  hot: 1,
};
const OVERVIEW = {
  snapshot: 5,
  unused: { likely: 0, public: 0, approximate: 0, tests_hidden: 0, left_out: 0 },
  complexity: { limit: 10, over_limit: 0, histogram: [] },
} as unknown as Overview;

useServerSession();

beforeEach(() => {
  resetStats();
  openProject(1);
  setLanguage("en");
});

function served(hotspots: HotspotsAnswer = ANSWER) {
  serve({
    "projects.list": () => answer([PROJECT_ROW]),
    "stats.overview": () => answer(OVERVIEW),
    "stats.hotspots": () => answer(hotspots),
    "stats.hotspot_series": () =>
      answer({
        points: [
          { created: 1, complexity: 20, changed: false },
          { created: 2, complexity: 34, changed: true },
        ],
      }),
  });
}

async function openHotspots() {
  render(() => <StatsScreen />);
  fireEvent.click(await screen.findByRole("tab", { name: /Hotspots/ }));
}

describe("the tab Hotspots (ADR 0194)", () => {
  it("shows the files as a picture and the details of the first one", async () => {
    served();
    await openHotspots();
    expect(
      await screen.findByRole("group", { name: "Files by changes and complexity" }),
    ).toBeTruthy();
    expect((await screen.findAllByText("OrderService.cs")).length).toBeGreaterThan(0);
    expect(await screen.findByText("Rank 1 of 2 files")).toBeTruthy();
    expect(
      await screen.findByRole("img", { name: /Complexity of the file per scan/ }),
    ).toBeTruthy();
  });

  it("asks for the window that is chosen", async () => {
    served();
    await openHotspots();
    fireEvent.click(await screen.findByRole("button", { name: "Last 100 scans" }));
    await waitFor(() => {
      const windows = fetchMock.mock.calls
        .filter(([path]) => path === "/api/v1/commands/stats.hotspots")
        .map(([, init]) => JSON.parse((init as RequestInit).body as string).window);
      expect(windows).toContain(100);
    });
  });

  it("shows a table whose file name opens the explorer", async () => {
    served();
    await openHotspots();
    fireEvent.click(await screen.findByRole("button", { name: "Table" }));
    const table = await screen.findByRole("table", { name: "Files by changes and complexity" });
    expect(table).toBeTruthy();
    fireEvent.click(
      await screen
        .findAllByRole("button", { name: "src/shop/OrderService.cs" })
        .then((all) => all[0]!),
    );
    expect(pendingFocus()).toMatchObject({ type: 1 });
  });

  it("says that there are too few scans instead of drawing a picture", async () => {
    served({ ...ANSWER, scans: 2, enough: false });
    await openHotspots();
    expect(await screen.findByText(/Not enough scans for trends yet \(2 of 5\)/)).toBeTruthy();
    expect(screen.queryByRole("group", { name: "Files by changes and complexity" })).toBeNull();
  });
});

describe("the geometry of the hotspots", () => {
  it("fits the files and the limits into the scales", () => {
    const scale = hotScale(ANSWER.files, [6, 10]);
    expect(scale.maxX).toBeGreaterThanOrEqual(25);
    expect(scale.maxY).toBeGreaterThanOrEqual(34);
    expect(scale.y(34)).toBeLessThan(scale.y(3));
    expect(hotTicks(10)[0]).toBe(0);
  });

  it("names only the hot files and makes the bigger file the bigger bubble", () => {
    const scale = hotScale(ANSWER.files, [6, 10]);
    const [first, second] = bubbles([HOT, file(2, "src/shop/Cart.cs", { loc: 10 })], scale);
    expect(first?.named).toBe(true);
    expect(second?.named).toBe(false);
    expect((first?.radius ?? 0) > (second?.radius ?? 0)).toBe(true);
  });

  it("draws a scan before the first sighting as a gap and marks the changes", () => {
    const points = [
      { created: 1, complexity: null, changed: false },
      { created: 2, complexity: 4, changed: true },
      { created: 3, complexity: 6, changed: false },
    ];
    expect(seriesPoints(points).split(" ")).toHaveLength(2);
    expect(changeMarks(points)).toHaveLength(1);
  });
});

describe("the keyboard in the hotspots", () => {
  it("selects a bubble and a table row with Enter", async () => {
    served();
    await openHotspots();
    const bubble = await screen.findByRole("button", { name: /Cart\.cs: 2 changes/ });
    expect(bubble.getAttribute("tabindex")).toBe("0");
    fireEvent.keyDown(bubble, { key: "Enter" });
    await waitFor(() => expect(bubble.getAttribute("aria-pressed")).toBe("true"));
    fireEvent.click(await screen.findByRole("button", { name: "Table" }));
    const rows = await screen.findAllByRole("row");
    const cart = rows.find((row) => row.textContent?.includes("Cart.cs"))!;
    expect(cart.getAttribute("tabindex")).toBe("0");
    fireEvent.keyDown(cart, { key: " " });
    await waitFor(() => expect(cart.getAttribute("aria-current")).toBe("true"));
  });
});
