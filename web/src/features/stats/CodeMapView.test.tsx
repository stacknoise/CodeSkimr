import { fireEvent, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { pendingFocus } from "../../shared/navigation/navigation";
import { answer } from "../../tests/commands";
import { openStatsTab, useStatsSession } from "../../tests/statsKit";
import { bandOf, groupsOf, layoutMap, nameFor, squarify } from "./treemap";
import type { CodeMapAnswer, MapFile } from "./types";

function file(
  path: string,
  loc: number,
  complexity: number,
  patch: Partial<MapFile> = {},
): MapFile {
  const folders = path.split("/").slice(0, -1);
  return {
    path,
    group: folders.slice(0, 2).join("/") || ".",
    language: "csharp",
    loc,
    complexity,
    first_type: loc,
    ...patch,
  };
}

const FILES = [
  file("src/shop/OrderService.cs", 1480, 34),
  file("src/shop/Cart.cs", 620, 18),
  file("src/api/Checkout.cs", 960, 22),
  file("src/api/Auth.cs", 620, 4),
  file("README.md", 40, 0, { first_type: null }),
];
const ANSWER: CodeMapAnswer = { files: FILES, total: 5, others_loc: 0, complexity_limit: 10 };
useStatsSession();

async function openMap(map: CodeMapAnswer = ANSWER) {
  await openStatsTab(/Code map/, { "stats.code_map": () => answer(map) });
}

describe("the tab Code map (ADR 0195)", () => {
  it("shows every file as an area and selects the first one", async () => {
    await openMap();
    expect(await screen.findByRole("group", { name: /Code map of the files/ })).toBeTruthy();
    expect(
      await screen.findByRole("button", { name: /OrderService\.cs: 1,480 lines/ }),
    ).toBeTruthy();
    expect((await screen.findAllByText("Lines")).length).toBeGreaterThan(0);
    expect(await screen.findByText("Limit: 10 Above the limit.")).toBeTruthy();
  });

  it("selects an area with the keyboard and opens the file in the explorer", async () => {
    await openMap();
    const area = await screen.findByRole("button", { name: /Auth\.cs: 620 lines/ });
    expect(area.getAttribute("tabindex")).toBe("0");
    fireEvent.keyDown(area, { key: "Enter" });
    await waitFor(() => expect(area.getAttribute("aria-pressed")).toBe("true"));
    fireEvent.click(await screen.findByRole("button", { name: "Open in the explorer" }));
    expect(pendingFocus()).toMatchObject({ type: 620 });
  });

  it("greys out the colour violations with its reason", async () => {
    await openMap();
    const button = await screen.findByRole("button", { name: "Violations" });
    expect((button as HTMLButtonElement).disabled).toBe(true);
    expect(button.getAttribute("title")).toBe("Run the convention check first.");
  });

  it("names the lines of the files that are not shown", async () => {
    await openMap({ ...ANSWER, others_loc: 5000, total: 9000 });
    expect(await screen.findByText(/5,000 more lines in files that are not shown/)).toBeTruthy();
  });
});

describe("the layout of the code map", () => {
  it("gives every area its share and keeps all of them inside the picture", () => {
    const placed = squarify(
      [30, 20, 10, 5].map((size) => ({ item: size, size })),
      { x: 0, y: 0, width: 100, height: 65 },
    );
    const total = placed.reduce((sum, entry) => sum + entry.rect.width * entry.rect.height, 0);
    expect(Math.round(total)).toBe(100 * 65);
    for (const entry of placed) {
      expect(entry.rect.x).toBeGreaterThanOrEqual(0);
      expect(entry.rect.x + entry.rect.width).toBeLessThanOrEqual(100.0001);
      expect(entry.rect.y + entry.rect.height).toBeLessThanOrEqual(65.0001);
      const share = (entry.rect.width * entry.rect.height) / total;
      expect(share).toBeCloseTo(entry.item / 65, 3);
    }
  });

  it("leaves out what has no size and an empty picture", () => {
    expect(squarify([{ item: 1, size: 0 }], { x: 0, y: 0, width: 10, height: 10 })).toEqual([]);
    expect(squarify([{ item: 1, size: 5 }], { x: 0, y: 0, width: 0, height: 10 })).toEqual([]);
  });

  it("groups the files by folder and lays the files of a group inside its frame", () => {
    const groups = groupsOf(FILES);
    expect(groups.map((group) => group.name).sort()).toEqual([".", "src/api", "src/shop"]);
    const layout = layoutMap(FILES, 1000, 560);
    expect(layout).toHaveLength(3);
    for (const entry of layout) {
      for (const placed of entry.files) {
        expect(placed.rect.x).toBeGreaterThanOrEqual(entry.frame.x);
        expect(placed.rect.y).toBeGreaterThanOrEqual(entry.frame.y);
        expect(placed.rect.x + placed.rect.width).toBeLessThanOrEqual(
          entry.frame.x + entry.frame.width + 0.0001,
        );
      }
    }
  });

  it("colours by bands of the limit and names only areas that have room", () => {
    expect(bandOf(2, 10)).toBe(0);
    expect(bandOf(10, 10)).toBe(3);
    expect(bandOf(11, 10)).toBe(4);
    expect(bandOf(40, 10)).toBe(5);
    const big = { x: 0, y: 0, width: 200, height: 60 };
    expect(nameFor(FILES[0]!, big)).toBe("OrderService.cs");
    expect(nameFor(FILES[0]!, { ...big, width: 30 })).toBeNull();
    expect(nameFor(FILES[0]!, { ...big, width: 60 })?.endsWith("…")).toBe(true);
  });
});
