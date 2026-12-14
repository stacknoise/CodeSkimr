import { fireEvent, screen, waitFor, within } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { pendingFocus } from "../../shared/navigation/navigation";
import { answer } from "../../tests/commands";
import { openStatsTab, useStatsSession } from "../../tests/statsKit";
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
const ANSWER: CodeMapAnswer = {
  snapshot: 5,
  files: FILES,
  total: 5,
  others_loc: 0,
  complexity_limit: 10,
};
useStatsSession();

async function openMap(map: CodeMapAnswer = ANSWER) {
  await openStatsTab(/Code map/, { "stats.code_map": () => answer(map) });
}

async function openFolder(name: RegExp) {
  fireEvent.click(await screen.findByRole("button", { name }));
}

describe("the tab Code map (ADR 0195)", () => {
  it("shows the folders first, with their numbers, and opens one on a click", async () => {
    await openMap();
    expect(await screen.findByRole("group", { name: /Code map of the files/ })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /OrderService\.cs/ })).toBeNull();
    await openFolder(/^src\/shop: 2,100 lines in 2 files/);
    expect(
      await screen.findByRole("button", { name: /OrderService\.cs: 1,480 lines/ }),
    ).toBeTruthy();
    expect((await screen.findAllByText("Lines")).length).toBeGreaterThan(0);
    expect(await screen.findByText("Limit: 10 Above the limit.")).toBeTruthy();
  });

  it("goes back with the way above the map and with Escape", async () => {
    await openMap();
    await openFolder(/^src\/api: 1,580 lines/);
    const trail = await screen.findByRole("navigation", { name: /Path of the folder/ });
    expect(trail.textContent).toBe("All folders›src/api");
    expect(
      within(trail)
        .getAllByRole("link")
        .map((link) => link.textContent),
    ).toEqual(["All folders"]);
    fireEvent.keyDown(await screen.findByRole("button", { name: /Auth\.cs: 620 lines/ }), {
      key: "Escape",
    });
    expect(await screen.findByRole("button", { name: /^src\/shop: 2,100 lines/ })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Auth\.cs/ })).toBeNull();
  });

  it("selects an area with the keyboard and opens the file in the explorer", async () => {
    await openMap();
    await openFolder(/^src\/api: 1,580 lines/);
    const area = await screen.findByRole("button", { name: /Auth\.cs: 620 lines/ });
    expect(area.getAttribute("tabindex")).toBe("0");
    fireEvent.keyDown(area, { key: "Enter" });
    await waitFor(() => expect(area.getAttribute("aria-pressed")).toBe("true"));
    fireEvent.click(await screen.findByRole("button", { name: "Open in the explorer" }));
    expect(pendingFocus()).toMatchObject({ type: 620 });
  });

  it("bundles files that are too small into one hatched area with their lines", async () => {
    const tiny = Array.from({ length: 80 }, (_, index) => file(`src/lib/f${index}.cs`, 3, 1));
    const files = [file("src/lib/Core.cs", 5000, 2), ...tiny];
    await openMap({ ...ANSWER, files, total: files.length });
    await openFolder(/^src\/lib: 5,240 lines in 81 files/);
    expect(await screen.findByRole("button", { name: /^\d+ more areas: \d+ lines/ })).toBeTruthy();
  });

  it("jumps to a folder with the dropdown", async () => {
    await openMap();
    const select = await screen.findByRole("combobox", { name: "Folder" });
    fireEvent.change(select, { target: { value: "src/shop" } });
    expect(await screen.findByRole("button", { name: /OrderService\.cs/ })).toBeTruthy();
  });

  it("greys out the colour violations with its reason", async () => {
    await openMap();
    const button = await screen.findByRole("button", { name: "Violations" });
    expect((button as HTMLButtonElement).disabled).toBe(true);
    expect(button.getAttribute("title")).toBe("This colour follows in a later version.");
  });

  it("names the lines of the files that are not shown", async () => {
    await openMap({ ...ANSWER, others_loc: 5000, total: 9000 });
    expect(await screen.findByText(/5,000 more lines in files that are not shown/)).toBeTruthy();
  });

  it("shows the hint of the other tabs before the first scan", async () => {
    await openMap({ ...ANSWER, snapshot: null, files: [], total: 0 });
    expect(await screen.findByText(/has not been scanned yet/)).toBeTruthy();
  });
  it("opens the bundle of small files on a click and closes it with the way and Escape", async () => {
    const small = Array.from({ length: 30 }, (_, index) => file(`src/lib/part${index}.cs`, 3, 2));
    const big = file("src/lib/Core.cs", 6000, 5);
    await openMap({ ...ANSWER, files: [big, ...small], total: 31 });
    await openFolder(/^src\/lib: /);
    const bundle = await screen.findByRole("button", { name: /more areas.*A click shows/ });
    fireEvent.click(bundle);
    const trail = await screen.findByRole("navigation", { name: /Path of the folder/ });
    expect(trail.textContent).toMatch(/more areas$/);
    expect(await screen.findAllByRole("button", { name: /part\d+\.cs: 3 lines/ })).not.toHaveLength(
      0,
    );
    fireEvent.keyDown(trail, { key: "Escape" });
    expect(await screen.findByRole("button", { name: /Core\.cs: 6,000 lines/ })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /part\d+\.cs/ })).toBeNull();
  });
});
