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

/** Renders the dialog of `row` with `sizes` served and waits until the table is there. */
async function shown(
  sizes: unknown,
  row: ProjectRow = ROW,
  extra: Record<string, () => Response> = {},
) {
  serve({ "projects.database_sizes": () => answer(sizes), ...extra });
  const view = render(() => <DatabaseSizesDialog row={row} onClose={() => undefined} />);
  await screen.findByText("refs_by_symbol");
  return view;
}

describe("the sizes of the database", () => {
  it("lists every table and index with its size and measures again on request", async () => {
    await shown(SIZES);
    const calls = () =>
      fetchMock.mock.calls.filter(([path]) => String(path).endsWith("projects.database_sizes"));
    expect(calls().length).toBe(1);
    fireEvent.click(screen.getByRole("button", { name: "Measure again" }));
    await screen.findByText("refs_by_symbol");
    expect(calls().length).toBe(2);
  });

  it("explains why the file size is not the sum of used and free", async () => {
    await shown(SIZES);
    expect(screen.getByText(/including the write-ahead log \(WAL\)/)).toBeTruthy();
  });

  it("says with its code what the server refuses", async () => {
    serve({ "projects.database_sizes": () => answer({ code: "PRS-101" }, 404) });
    render(() => <DatabaseSizesDialog row={ROW} onClose={() => undefined} />);
    expect(await screen.findByRole("alert")).toHaveTextContent("PRS-101");
  });
});

describe("shrinking the file", () => {
  const FREE = { ...SIZES, free_bytes: 6000 };
  const shrink = () => screen.getByRole("button", { name: "Shrink file" }) as HTMLButtonElement;
  const compact = (body: unknown, status = 200) => ({
    "projects.compact": () => answer(body, status),
  });

  it("shrinks the file, says the sizes and measures again", async () => {
    await shown(FREE, ROW, compact({ project: 1, before_bytes: 18000, after_bytes: 12000 }));
    fireEvent.click(shrink());
    expect(await screen.findByText(/Shrunk from/)).toBeTruthy();
    const measured = fetchMock.mock.calls.filter(([path]) =>
      String(path).endsWith("projects.database_sizes"),
    );
    expect(measured.length).toBe(2);
  });

  it("says with its code why the disk is too small", async () => {
    await shown(FREE, ROW, compact({ code: "STO-502" }, 507));
    fireEvent.click(shrink());
    expect(await screen.findByRole("alert")).toHaveTextContent("STO-502");
  });

  it("is off when little of the file is free, and says why", async () => {
    await shown({ ...SIZES, free_bytes: 100 });
    expect(shrink().disabled).toBe(true);
    expect(shrink().title).toMatch(/less than a tenth/);
  });

  it("is off while a scan runs, and says why", async () => {
    await shown(FREE, { ...ROW, running: true });
    expect(shrink().disabled).toBe(true);
    expect(shrink().title).toMatch(/while a scan runs/);
  });
});

describe("the dialog while a scan runs", () => {
  it("cannot measure again, and the bars have a width CSS understands in German", async () => {
    setLanguage("de");
    await shown(SIZES, { ...ROW, running: true });
    const again = screen
      .getAllByRole("button")
      .find((b) => b.hasAttribute("title") && b.title !== "Spalten");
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

  it("says in a tooltip what each table and index is for", async () => {
    const real = (name: string, kind: string, table: string): DatabaseSpace => ({
      name,
      kind: kind as DatabaseSpace["kind"],
      table,
      bytes: 1000,
      unused_bytes: 0,
      cells: 5,
    });
    serve({
      "projects.database_sizes": () =>
        answer({
          ...SIZES,
          entries: [
            real("symbol_references", "table", "symbol_references"),
            real("references_by_target", "index", "symbol_references"),
            real("symbols_by_kind", "index", "symbol_rows"),
            real("sqlite_autoindex_files_1", "index", "files"),
            real("refs_by_symbol", "index", "unknown"),
          ],
        }),
    });
    render(() => <DatabaseSizesDialog row={ROW} onClose={() => undefined} />);
    await screen.findByText("refs_by_symbol");
    const title = (name: string) => screen.getByText(name).getAttribute("title");
    expect(title("symbol_references")).toMatch(/Every place where one symbol uses another/);
    expect(title("references_by_target")).toMatch(/usages of a symbol/);
    expect(title("symbols_by_kind")).toMatch(/index of the table symbol_rows.*The symbols/i);
    expect(title("sqlite_autoindex_files_1")).toMatch(/unique/);
    expect(title("refs_by_symbol")).toMatch(/index of the table unknown/i);
  });
});
