import { describe, expect, it } from "vitest";
import { BLOCK_REASON, type BrowseFolder } from "./groupConsts";
import { blockedBy, initialOpen, lastPart, suggestions, visibleRows } from "./groupTree";

function folder(path: string, suggested = false): BrowseFolder {
  return { path, files: 2, lines: 30, languages: [], markers: [], suggested, blocked: null };
}

const FOLDERS = [
  folder(""),
  folder("src"),
  folder("src/backend", true),
  folder("src/backend/api"),
  folder("src/web", true),
  folder("docs"),
];

describe("blockedBy", () => {
  it("blocks a taken folder, the ones below it and the ones above it", () => {
    const taken = ["src/backend"];
    expect(blockedBy("src/backend", taken)).toEqual({
      reason: BLOCK_REASON.same,
      by: "src/backend",
    });
    expect(blockedBy("src/backend/api", taken)?.reason).toBe(BLOCK_REASON.inside);
    expect(blockedBy("src", taken)?.reason).toBe(BLOCK_REASON.contains);
    expect(blockedBy("src/backend2", taken)).toBeNull();
    expect(blockedBy("src/web", taken)).toBeNull();
  });

  it("never lets the browsed folder itself be chosen", () => {
    expect(blockedBy("", ["src/web"])?.reason).toBe(BLOCK_REASON.contains);
  });
});

describe("visibleRows", () => {
  it("shows the root only while it is closed", () => {
    const rows = visibleRows(FOLDERS, new Set(), "", "shop");
    expect(rows.map((row) => row.name)).toEqual(["shop"]);
    expect(rows[0]?.hasChildren).toBe(true);
  });

  it("shows the children of the open folders with their depth", () => {
    const rows = visibleRows(FOLDERS, new Set(["", "src"]), "", "shop");
    expect(rows.map((row) => [row.name, row.depth])).toEqual([
      ["shop", 0],
      ["src", 1],
      ["backend", 2],
      ["web", 2],
      ["docs", 1],
    ]);
  });

  it("finds folders by a part of their path, flat, without the root", () => {
    const rows = visibleRows(FOLDERS, new Set(), "WEB", "shop");
    expect(rows.map((row) => row.folder.path)).toEqual(["src/web"]);
  });
});

describe("suggestions and names", () => {
  it("suggests the folders with a marker that nothing blocks", () => {
    expect(suggestions(FOLDERS, [])).toEqual(["src/backend", "src/web"]);
    expect(suggestions(FOLDERS, ["src/web"])).toEqual(["src/backend"]);
  });

  it("names a folder by its last part", () => {
    expect(lastPart("src/backend", "shop")).toBe("backend");
    expect(lastPart("", "shop")).toBe("shop");
  });
});

describe("initialOpen", () => {
  it("opens the root and the folders above a suggestion", () => {
    expect([...initialOpen(FOLDERS)].sort()).toEqual(["", "src"]);
  });
});
