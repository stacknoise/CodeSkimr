import { fireEvent, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { pendingFocus } from "../../shared/navigation/navigation";
import {
  answer,
  fetchMock,
  lastAskedLanguage,
  openStatsTab,
  useStatsSession,
} from "../../tests/statsKit";
import { bubbles, changeMarks, hotScale, hotTicks, seriesDots, seriesPoints } from "./hotGeometry";
import type { HotFile, HotspotsAnswer } from "./types";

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
useStatsSession();

function served(hotspots: HotspotsAnswer = ANSWER) {
  return {
    "stats.hotspots": () => answer(hotspots),
    "stats.hotspot_series": () =>
      answer({
        points: [
          { created: 1, complexity: 20, changed: false },
          { created: 2, complexity: 34, changed: true },
        ],
      }),
  };
}

async function openHotspots(hotspots: HotspotsAnswer = ANSWER) {
  await openStatsTab(/Hotspots/, served(hotspots));
}

describe("the tab Hotspots (ADR 0194)", () => {
  it("shows the files as a picture and the details of the first one", async () => {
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
    await openHotspots();
    fireEvent.change(await screen.findByRole("combobox", { name: "Time span" }), {
      target: { value: "100" },
    });
    await waitFor(() => {
      const windows = fetchMock.mock.calls
        .filter(([path]) => path === "/api/v1/commands/stats.hotspots")
        .map(([, init]) => JSON.parse((init as RequestInit).body as string).window);
      expect(windows).toContain(100);
    });
  });

  it("cuts the files to one language", async () => {
    await openHotspots();
    fireEvent.change(await screen.findByLabelText("Language"), { target: { value: "csharp" } });
    await waitFor(() => expect(lastAskedLanguage("stats.hotspots")).toBe("csharp"));
  });

  it("shows a table whose file name opens the explorer", async () => {
    await openHotspots();
    fireEvent.change(await screen.findByRole("combobox", { name: "View" }), {
      target: { value: "table" },
    });
    const table = await screen.findByRole("table", { name: "Files by changes and complexity" });
    expect(table).toBeTruthy();
    fireEvent.click(
      await screen
        .findAllByRole("button", { name: "src/shop/OrderService.cs" })
        .then((all) => all[0]!),
    );
    expect(pendingFocus()).toMatchObject({ type: 1 });
  });

  it("shows a file without a type as a greyed-out name with the reason", async () => {
    const files = ANSWER.files.map((file, index) => ({
      ...file,
      first_type: index === 0 ? null : 1,
    }));
    await openHotspots({ ...ANSWER, files });
    fireEvent.change(await screen.findByRole("combobox", { name: "View" }), {
      target: { value: "table" },
    });
    const name = (await screen.findAllByRole("button", { name: files[0]!.path }))[0]!;
    expect((name as HTMLButtonElement).disabled).toBe(true);
    expect(name.getAttribute("title")).toMatch(/No jump possible/);
  });

  it("names the history instead of the window when the history is shorter", async () => {
    await openHotspots({ ...ANSWER, scans: 8 });
    expect(await screen.findByText(/over all 8 scans so far/)).toBeTruthy();
  });

  it("sorts the table by the rank", async () => {
    await openHotspots();
    fireEvent.change(await screen.findByRole("combobox", { name: "View" }), {
      target: { value: "table" },
    });
    expect(await screen.findByRole("button", { name: /^#/ })).toBeTruthy();
  });

  it("says that there are too few scans instead of drawing a picture", async () => {
    await openHotspots({ ...ANSWER, scans: 2, enough: false });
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

  it("places a dot for every scan, none for a scan before the first sighting", () => {
    const dots = seriesDots([
      { created: 1, complexity: null, changed: false },
      { created: 2, complexity: 4, changed: true },
      { created: 3, complexity: 8, changed: false },
    ]);
    expect(dots.map((dot) => dot.y === null)).toEqual([true, false, false]);
    expect(dots[2]!.y!).toBeLessThan(dots[1]!.y!);
    expect(dots[0]!.x).toBeLessThan(dots[2]!.x);
  });
});

describe("the keyboard in the hotspots", () => {
  it("selects a bubble and a table row with Enter", async () => {
    await openHotspots();
    const bubble = await screen.findByRole("button", { name: /Cart\.cs: 2 changes/ });
    expect(bubble.getAttribute("tabindex")).toBe("0");
    fireEvent.keyDown(bubble, { key: "Enter" });
    await waitFor(() => expect(bubble.getAttribute("aria-pressed")).toBe("true"));
    fireEvent.change(await screen.findByRole("combobox", { name: "View" }), {
      target: { value: "table" },
    });
    const rows = await screen.findAllByRole("row");
    const cart = rows.find((row) => row.textContent?.includes("Cart.cs"))!;
    expect(cart.getAttribute("tabindex")).toBe("0");
    fireEvent.keyDown(cart, { key: " " });
    await waitFor(() => expect(cart.getAttribute("aria-current")).toBe("true"));
  });

  describe("from the Git history (ADR 0263)", () => {
    const GIT = {
      enabled: true,
      months: 3,
      commit_limit: 3,
      complexity_limit: 10,
      files: [
        {
          path: "src/shop/Billing.cs",
          commits: 12,
          complexity: 30,
          loc: 200,
          first_type: 5,
          hot: true,
          rank: 1,
        },
      ],
      total: 1,
      hot: 1,
    };

    async function openGit() {
      await openStatsTab(/Hotspots/, { ...served(), "git_history.hotspots": () => answer(GIT) });
    }

    it("counts commits, offers the choice of the source and asks for no series", async () => {
      await openGit();
      expect((await screen.findAllByText("Billing.cs")).length).toBeGreaterThan(0);
      expect(await screen.findByText("Commits in 3 months")).toBeTruthy();
      expect(await screen.findByRole("combobox", { name: "Source" })).toBeTruthy();
      expect(screen.queryByRole("img", { name: /Complexity of the file per scan/ })).toBeNull();
      const asked = fetchMock.mock.calls.map(([path]) => path);
      expect(asked).not.toContain("/api/v1/commands/stats.hotspot_series");
    });

    it("asks for the months that are chosen and goes back to the scans on request", async () => {
      await openGit();
      fireEvent.change(await screen.findByRole("combobox", { name: "Time span" }), {
        target: { value: "12" },
      });
      await waitFor(() => {
        const months = fetchMock.mock.calls
          .filter(([path]) => path === "/api/v1/commands/git_history.hotspots")
          .map(([, init]) => JSON.parse((init as RequestInit).body as string).months);
        expect(months).toContain(12);
      });
      fireEvent.change(await screen.findByRole("combobox", { name: "Source" }), {
        target: { value: "scan" },
      });
      expect((await screen.findAllByText("OrderService.cs")).length).toBeGreaterThan(0);
    });

    it("falls back to the scans, with their series, when the Git command fails", async () => {
      await openStatsTab(/Hotspots/, {
        ...served(),
        "git_history.hotspots": () => answer({ code: "STO-100" }, 500),
      });
      expect((await screen.findAllByText("OrderService.cs")).length).toBeGreaterThan(0);
      expect(
        await screen.findByRole("img", { name: /Complexity of the file per scan/ }),
      ).toBeTruthy();
      expect(screen.queryByRole("combobox", { name: "Source" })).toBeNull();
    });

    it("keeps the choice of the source and shows the series again for the scans", async () => {
      await openGit();
      await screen.findAllByText("Billing.cs");
      fireEvent.change(await screen.findByRole("combobox", { name: "Source" }), {
        target: { value: "scan" },
      });
      expect(
        await screen.findByRole("img", { name: /Complexity of the file per scan/ }),
      ).toBeTruthy();
      expect(
        (await screen.findByRole("combobox", { name: "Source" })) as HTMLSelectElement,
      ).toHaveProperty("value", "scan");
    });

    it("offers no source while the project does not read its Git history", async () => {
      await openStatsTab(/Hotspots/, {
        ...served(),
        "git_history.hotspots": () => answer({ ...GIT, enabled: false, files: [] }),
      });
      expect((await screen.findAllByText("OrderService.cs")).length).toBeGreaterThan(0);
      expect(screen.queryByRole("combobox", { name: "Source" })).toBeNull();
    });
  });
});
