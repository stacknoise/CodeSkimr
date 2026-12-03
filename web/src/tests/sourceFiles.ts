import { readdirSync, statSync } from "node:fs";
import { join } from "node:path";

/** The `src` folder of the web client. */
export const SRC = join(__dirname, "..");
/** The folders whose components the guard tests of the UI principles read. */
const FOLDERS = ["features", "shared", "app"].map((name) => join(SRC, name));

function sourcesIn(folder: string): string[] {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    if (statSync(path).isDirectory()) return sourcesIn(path);
    return path.endsWith(".tsx") && !path.endsWith(".test.tsx") ? [path] : [];
  });
}

/** Every component file (`.tsx`, no tests) of the client, for the tests that guard a UI principle. */
export function componentFiles(): string[] {
  return FOLDERS.flatMap(sourcesIn);
}

function stylesIn(folder: string): string[] {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    if (statSync(path).isDirectory()) return stylesIn(path);
    return path.endsWith(".css") ? [path] : [];
  });
}

/** Every style file (`.css`) of the client, for the tests that guard a UI principle. */
export function styleFiles(): string[] {
  return stylesIn(SRC);
}
