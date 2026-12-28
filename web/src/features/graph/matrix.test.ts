import { describe, expect, it } from "vitest";
import { MARKDOWN } from "./consts";
import { buildMatrix, cellAt, depthsOf, isPeerGroup, largest, matrixMarkdown } from "./matrix";
import { neighbour } from "./MatrixScreen";
import { BANDS, modelLink as link, modelRow as row } from "../../tests/modules-model";

const ROWS = [row("Api", "app"), row("Db", "data"), row("Lone", null), row("Users", "data")];
const LINKS = [
  link("Api", "Users", 5),
  link("Users", "Db", 14),
  link("Db", "Api", 2, { violates_layering: true }),
];

describe("the dependency matrix", () => {
  it("finds the largest of very many numbers without a spread", () => {
    expect(
      largest(
        Array.from({ length: 300000 }, (_, at) => at),
        1,
      ),
    ).toBe(299999);
    expect(largest([], 1)).toBe(1);
  });

  it("counts the depth of a module, a ring as one module", () => {
    const depth = depthsOf(
      ["a", "b", "c", "d"],
      [link("a", "b", 1), link("b", "a", 1), link("c", "a", 1)],
    );
    expect(depth.get("a")).toBe(0);
    expect(depth.get("b")).toBe(0);
    expect(depth.get("c")).toBe(1);
    expect(depth.get("d")).toBe(0);
  });

  it("orders by layer (the one the others use first), by depth, then by name", () => {
    const model = buildMatrix(ROWS, [link("Api", "Users", 5), link("Users", "Db", 14)], BANDS, {
      grouped: true,
      language: "en",
    });
    expect(model.modules).toEqual(["Db", "Users", "Api", "Lone"]);
    expect(model.groups.map((group) => [group.layer, group.start, group.size])).toEqual([
      ["data", 0, 2],
      ["app", 2, 1],
      [null, 3, 1],
    ]);
  });

  it("orders by depth alone when it is not grouped", () => {
    const model = buildMatrix(ROWS, [link("Api", "Users", 5), link("Users", "Db", 14)], BANDS, {
      grouped: false,
      language: "en",
    });
    expect(model.modules).toEqual(["Db", "Lone", "Users", "Api"]);
  });

  it("marks violations and cycles and gives the most used cell the last step", () => {
    const model = buildMatrix(
      ROWS,
      [...LINKS, link("Users", "Api", 1, { in_cycle: true })],
      BANDS,
      { grouped: true, language: "en" },
    );
    expect(cellAt(model, "Db", "Api")?.violation).toBe(true);
    expect(cellAt(model, "Users", "Api")?.cycle).toBe(true);
    expect(cellAt(model, "Users", "Db")?.step).toBe(5);
    expect(cellAt(model, "Api", "Db")).toBeUndefined();
  });

  it("leaves out a dependency on a module that is not shown", () => {
    const model = buildMatrix([row("A", null)], [link("A", "Gone", 3)], [], {
      grouped: true,
      language: "en",
    });
    expect(model.cells.size).toBe(0);
  });

  it("writes the filled cells as a Markdown table", () => {
    const model = buildMatrix([row("A", null), row("B", null)], [link("B", "A", 3)], [], {
      grouped: true,
      language: "en",
    });
    expect(matrixMarkdown(model, "uses", MARKDOWN).split("\n")).toEqual([
      "| uses | A | B |",
      "| --- | --- | --- |",
      "| A |  |  |",
      "| B | 3 |  |",
    ]);
  });

  it("moves along a row or a column to the next filled cell", () => {
    const rows = [row("A", null), row("B", null), row("C", null)];
    const model = buildMatrix(rows, [link("B", "A", 1), link("C", "A", 2)], [], {
      grouped: true,
      language: "en",
    });
    const start = cellAt(model, "B", "A")!;
    expect(neighbour(model, start, { row: 1, column: 0 })?.from).toBe("C");
    expect(neighbour(model, start, { row: -1, column: 0 })).toBeNull();
    expect(neighbour(model, start, { row: 0, column: 1 })).toBeNull();
  });

  describe("with layers of one row and a side lane (ADR 0280)", () => {
    const band = (name: string, rank: number, lane = false) => ({
      name,
      rank,
      y: 0,
      height: 10,
      ...(lane ? { lane } : {}),
    });
    const bands = [band("web", 0), band("api", 0), band("core", 1), band("tools", 2, true)];
    const rows = [
      row("W1", "web"),
      row("A1", "api"),
      row("W2", "web"),
      row("T1", "tools"),
      row("C1", "core"),
      row("A2", "api"),
    ];
    const model = buildMatrix(rows, [], bands, { grouped: true, language: "en" });

    it("keeps the modules of two peer layers apart and puts the side lane last", () => {
      expect(model.modules).toEqual(["C1", "W1", "W2", "A1", "A2", "T1"]);
      expect(model.groups.map((group) => group.layer)).toEqual(["core", "web", "api", "tools"]);
    });

    it("tells the groups of one row from a step to the next row", () => {
      expect(model.groups.map((_, at) => isPeerGroup(model, at))).toEqual([
        false,
        false,
        true,
        false,
      ]);
    });

    it("knows no peers where the rows of the map are not given", () => {
      const { ranks: _ranks, ...plain } = model;
      expect(isPeerGroup(plain, 2)).toBe(false);
    });
  });
});
