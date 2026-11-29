// Checks the screens that the chapters of the manual name (issue #916, ADR 0127): each one must
// exist in all three themes, an e2e test must write it, and it must not be older than that test
// (a test that changed after its screens needs `UPDATE_SCREENSHOTS=1` once more).
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

export const THEMES = ["hell", "petrol", "dunkel"];
const SHOT = /^(?:\.\.\/)+screenshots\/(.+)-petrol\.png$/;

/** `{dir, stem}` of a screen named in a chapter: the folder below `docs/screenshots` ("" for the
 * top) and the file name without the theme. */
export function screenOf(source) {
  const match = SHOT.exec(source);
  if (!match) {
    return null;
  }
  const at = match[1].lastIndexOf("/");
  return { dir: at < 0 ? "" : match[1].slice(0, at), stem: at < 0 ? match[1] : match[1].slice(at + 1) };
}

/** The e2e tests that write a screen: those that name its folder, or, for a screen at the top
 * of `docs/screenshots`, those that write that folder and a file of this name. `specs` is
 * `[{file, text}]`. */
export function writersOf(screen, specs) {
  const escaped = screen.dir.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const folder = screen.dir === "" ? /docs\/screenshots["'`)]/ : new RegExp(`docs/screenshots/${escaped}["'\`/)]`);
  return specs.filter(({ text }) => folder.test(text) && (screen.dir !== "" || text.includes(`\`${screen.stem}-\${theme}\``)));
}

/** The problems of one screen: `time(path)` is the seconds of the last commit of a file (0 if
 * it has none), `exists(path)` tells whether a file is there. */
export function problemsOf(screen, specs, { shots, exists, time }) {
  const name = join(screen.dir, screen.stem);
  const problems = [];
  for (const theme of THEMES) {
    if (!exists(join(shots, `${name}-${theme}.png`))) {
      problems.push(`${name}-${theme}.png is missing`);
    }
  }
  const writers = writersOf(screen, specs);
  if (writers.length === 0) {
    problems.push(`${name}: no e2e test writes this screen (only screens of web/e2e are shown in the manual)`);
  }
  for (const theme of THEMES) {
    const file = join(shots, `${name}-${theme}.png`);
    const shotTime = exists(file) ? time(file) : 0;
    for (const spec of writers) {
      if (shotTime !== 0 && shotTime < time(spec.file)) {
        problems.push(`${name}-${theme}.png is older than ${spec.file}: run it again with UPDATE_SCREENSHOTS=1`);
      }
    }
  }
  return problems;
}

/** The seconds of the last commit that touched `path`, 0 if none (a file not committed yet). */
export function commitTime(root, path) {
  const out = execFileSync("git", ["log", "-1", "--format=%ct", "--", path], { cwd: root, encoding: "utf8" });
  return Number(out.trim()) || 0;
}

/** Whether the history is cut off, so that no time can be compared. */
export function shallow(root) {
  try {
    return execFileSync("git", ["rev-parse", "--is-shallow-repository"], { cwd: root, encoding: "utf8" }).trim() !== "false";
  } catch {
    return true;
  }
}

/** Reads the e2e tests of `web/e2e`. */
export function readSpecs(root) {
  const folder = join(root, "web/e2e");
  return readdirSync(folder)
    .filter((name) => name.endsWith(".spec.ts"))
    .map((name) => ({ file: `web/e2e/${name}`, text: readFileSync(join(folder, name), "utf8") }));
}

/** Checks every screen in `sources` (the image paths of the chapters); throws with all problems.
 * Without history (a shallow clone) the age is not compared; the result says so. */
export function checkScreens(root, sources) {
  const screens = new Map();
  for (const source of sources) {
    const screen = screenOf(source);
    if (screen) {
      screens.set(`${screen.dir}/${screen.stem}`, screen);
    }
  }
  const specs = readSpecs(root);
  const cut = shallow(root);
  const environment = {
    shots: join(root, "docs/screenshots"),
    exists: existsSync,
    time: (path) => (cut ? 0 : commitTime(root, path)),
  };
  const problems = [...screens.values()].flatMap((screen) => problemsOf(screen, specs, environment));
  if (problems.length > 0) {
    throw new Error(`screens of the manual:\n  ${problems.join("\n  ")}`);
  }
  return { screens: screens.size, compared: !cut };
}
