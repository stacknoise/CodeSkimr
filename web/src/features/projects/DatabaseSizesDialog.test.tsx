import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { DatabaseSizesDialog } from "./DatabaseSizesDialog";
import { DB_SIZES_COLUMN } from "./consts";
import { sortSpaces } from "./sizesOrder";
import type { DatabaseSpace, ProjectRow } from "./types";

const ENTRIES: DatabaseSpace[] = [
  { name: "refs", kind: "table", table: "refs", bytes: 9000, unused_bytes: 100, cells: 50 },
  { name: "refs_by_symbol", kind: "index", table: "refs", bytes: 4000, unused_bytes: 0, cells: 50 },
  { name: "files", kind: "table", table: "files", bytes: 1000, unused_bytes: 10, cells: 5 },
];
const SIZES = { page_bytes: 4096, free_bytes: 2000, used_bytes: 12000, entries: ENTRIES };

const ROW = {
  id: 1,
  name: "shop",
  kind: "folder",
  location: "/work/shop",
  database: { path: "/data/1.db", size_bytes: 14000, state: "ok" },
  running: false,
} as unknown as ProjectRow;

useServerSession();

describe("the sizes of the database", () => {
  it("lists every table and index with its size and measures again on request", async () => {
    serve({ "projects.database_sizes": () => answer(SIZES) });
    render(() => <DatabaseSizesDialog row={ROW} onClose={() => undefined} />);
    expect(await screen.findByText("refs_by_symbol")).toBeTruthy();
    const calls = () =>
      fetchMock.mock.calls.filter(([path]) => String(path).endsWith("projects.database_sizes"));
    expect(calls().length).toBe(1);
    fireEvent.click(screen.getByRole("button", { name: "Measure again" }));
    await screen.findByText("refs_by_symbol");
    expect(calls().length).toBe(2);
  });

  it("explains why the file size is not the sum of used and free", async () => {
    serve({ "projects.database_sizes": () => answer(SIZES) });
    render(() => <DatabaseSizesDialog row={ROW} onClose={() => undefined} />);
    await screen.findByText("refs_by_symbol");
    expect(screen.getByText(/including the write-ahead log \(WAL\)/)).toBeTruthy();
  });

  it("says with its code what the server refuses", async () => {
    serve({ "projects.database_sizes": () => answer({ code: "PRS-101" }, 404) });
    render(() => <DatabaseSizesDialog row={ROW} onClose={() => undefined} />);
    expect(await screen.findByRole("alert")).toHaveTextContent("PRS-101");
  });
});

describe("the dialog while a scan runs", () => {
  it("cannot measure again, and the bars have a width CSS understands in German", async () => {
    setLanguage("de");
    serve({ "projects.database_sizes": () => answer(SIZES) });
    render(() => <DatabaseSizesDialog row={{ ...ROW, running: true }} onClose={() => undefined} />);
    await screen.findByText("refs_by_symbol");
    const again = screen.getAllByRole("button").find((b) => b.hasAttribute("title"));
    expect((again as HTMLButtonElement).disabled).toBe(true);
    const widths = Array.from(document.querySelectorAll<HTMLElement>("[style*='width']")).map(
      (el) => el.style.width,
    );
    expect(widths).toContain("75%");
    setLanguage("en");
  });
});

describe("the order of the sizes", () => {
  it("keeps the order of the server without a sort and sorts by a column", () => {
    expect(sortSpaces(ENTRIES, "en", null).map((s) => s.name)).toEqual([
      "refs",
      "refs_by_symbol",
      "files",
    ]);
    const sorted = sortSpaces(ENTRIES, "en", {
      column: DB_SIZES_COLUMN.name,
      direction: "ascending",
    });
    expect(sorted.map((s) => s.name)).toEqual(["files", "refs", "refs_by_symbol"]);
  });
});
