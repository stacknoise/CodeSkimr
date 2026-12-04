import { describe, expect, it } from "vitest";
import type { ScopeFolder } from "./scope";
import { foldable, visibleFolders } from "./scopeTree";

function folder(path: string): ScopeFolder {
  return { path, files: 1, covered: true, left_out: false, languages: [], project_files: [] };
}

const FOLDERS = ["languages", "languages/rust", "languages/rust/tests", "tools", "web"].map(folder);

describe("the folder tree of the scope", () => {
  it("knows the folders that hold folders", () => {
    expect([...foldable(FOLDERS)].sort()).toEqual(["languages", "languages/rust"]);
  });

  it("hides what a folded folder holds", () => {
    const paths = visibleFolders(FOLDERS, new Set(["languages"]), []).map((entry) => entry.path);
    expect(paths).toEqual(["languages", "tools", "web"]);
  });

  it("shows hits with the folders above them and ignores folding", () => {
    const paths = visibleFolders(FOLDERS, new Set(["languages"]), ["tests"]).map(
      (entry) => entry.path,
    );
    expect(paths).toEqual(["languages", "languages/rust", "languages/rust/tests"]);
  });
});
