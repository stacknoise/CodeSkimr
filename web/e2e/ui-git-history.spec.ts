// The Git history in the screens (ADR 0263, issue #2074): a real Git repository is added as a
// project, the history is switched on and read from the tab "Git history", and the explorer shows
// the columns of the member table, the history of a member and the tickets. The server is the real
// one. `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/git-history/.
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import {
  expect,
  keepLaunchFile,
  listedProject,
  openInExplorer,
  shot,
  showTab,
  submitFolder,
  test,
} from "./fixtures";

/** The tree nodes that lead to the type under test. */
const TREE_PATH = ["Demo", "Calculator"];

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/git-history");
const VIEWPORT = { width: 1440, height: 900 };
const THEMES = ["hell", "petrol", "dunkel"];
const DAY_MS = 86_400_000;
const READ_MS = 60_000;
/** The people of the invented history (ADR 0017). */
const PEOPLE = [
  { name: "Mira Falk", mail: "mira.falk@example.org" },
  { name: "Jonas Reith", mail: "jonas.reith@example.org" },
];

const CALCULATOR = (add: string, sub: string) =>
  `namespace Demo;\n\npublic class Calculator\n{\n    public int Add(int a, int b) { return ${add}; }\n\n    public int Sub(int a, int b) { return ${sub}; }\n}\n`;

/** The commits of the history: the message, the person, the days ago and the file text. */
const COMMITS = [
  {
    message: "feat: calculator with Add and Sub #12",
    who: 0,
    ago: 200,
    add: "a + b",
    sub: "a - b",
  },
  {
    message: "fix: Add must not overflow #12",
    who: 1,
    ago: 90,
    add: "checked(a + b)",
    sub: "a - b",
  },
  {
    message: "fix: Add rounds nothing #14",
    who: 0,
    ago: 40,
    add: "checked(a + b + 0)",
    sub: "a - b",
  },
  {
    message: "refactor: Sub in checked context SHOP-3",
    who: 1,
    ago: 10,
    add: "checked(a + b + 0)",
    sub: "checked(a - b)",
  },
];

/** Runs `git` in `folder` for the person `who`, `ago` days back. */
function git(folder: string, args: string[], who = 0, ago = 0): void {
  const date = new Date(Date.now() - ago * DAY_MS).toISOString();
  const person = PEOPLE[who] ?? PEOPLE[0]!;
  execFileSync("git", args, {
    cwd: folder,
    env: {
      ...process.env,
      GIT_AUTHOR_NAME: person.name,
      GIT_AUTHOR_EMAIL: person.mail,
      GIT_COMMITTER_NAME: person.name,
      GIT_COMMITTER_EMAIL: person.mail,
      GIT_AUTHOR_DATE: date,
      GIT_COMMITTER_DATE: date,
    },
  });
}

/** A folder with a Git repository of the four commits above. */
function repository(name: string): string {
  const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name);
  mkdirSync(folder);
  git(folder, ["init", "-q", "-b", "main"]);
  for (const commit of COMMITS) {
    writeFileSync(path.join(folder, "Calculator.cs"), CALCULATOR(commit.add, commit.sub));
    git(folder, ["add", "Calculator.cs"]);
    git(folder, ["commit", "-q", "-m", commit.message], commit.who, commit.ago);
  }
  return folder;
}

for (const theme of THEMES) {
  test.describe(`the Git history (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`is switched on, read and shown in the explorer, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      test.setTimeout(240_000);
      await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
      const name = `gitdemo${theme}`;
      const folder = repository(name);
      const { copy } = keepLaunchFile(await harness.launchFile());
      await page.goto(`file://${copy}`);
      await submitFolder(page, folder);
      const row = await listedProject(page, name);
      await row.click({ position: { x: 4, y: 4 } });

      // The history is off until the owner switches it on; the explorer says so.
      await showTab(page, "Git history");
      const read = page.getByRole("switch", { name: /Read Git history/ });
      await expect(read).toHaveAttribute("aria-checked", "false");
      await shot(page, SHOTS, `git-history-off-${theme}`, info);

      // Switch on, read, and the numbers of the stored history appear.
      await read.click();
      await expect(read).toHaveAttribute("aria-checked", "true");
      await page.getByRole("button", { name: "Read now" }).click();
      await expect(page.getByText(/4 commits by 2 authors/)).toBeVisible({ timeout: READ_MS });

      // The ticket patterns are chips; the link template builds the address of a ticket.
      for (const pattern of ["#(\\d+)", "SHOP-(\\d+)"]) {
        await page.getByLabel("New ticket pattern").fill(pattern);
        await page.getByRole("button", { name: "Add pattern" }).click();
        await expect(page.getByText(pattern, { exact: true })).toBeVisible({ timeout: READ_MS });
      }
      await page.getByLabel("Link template").fill("https://tracker.example/browse/{id}");
      await page.getByRole("button", { name: "Save link template" }).click();
      await expect(page.getByRole("button", { name: "Save link template" })).toBeDisabled();
      await shot(page, SHOTS, `git-history-tab-${theme}`, info);

      // The explorer: three columns in the member table, sortable.
      await openInExplorer(page);
      for (const node of TREE_PATH) {
        await page.getByText(node, { exact: true }).click();
      }
      await expect(page.getByRole("columnheader", { name: /Last changed/ })).toBeVisible({
        timeout: READ_MS,
      });
      await expect(page.getByRole("columnheader", { name: /Changes 12 mo\./ })).toBeVisible();
      await expect(page.getByRole("columnheader", { name: /Trend/ })).toBeVisible();
      // The table is wide with the side panel open; the owner hides the columns that the picture
      // does not need (the choice of the columns is kept, ADR 0262), so that the new ones show.
      await page.getByRole("button", { name: "Columns" }).click();
      const menu = page.getByRole("group", { name: "Columns" });
      for (const column of ["Annotations", "Access", "Type / signature", "CC", "Uses"]) {
        await menu.getByRole("switch", { name: column, exact: true }).click();
      }
      await page.getByRole("button", { name: "Columns" }).click();
      await expect(page.getByRole("columnheader", { name: /Trend/ })).toBeVisible();
      // Opening the menu scrolled the table to its gear; the picture starts at the name column.
      await page.evaluate(() => {
        for (const element of document.querySelectorAll("*")) {
          element.scrollLeft = 0;
        }
      });
      await shot(page, SHOTS, `git-history-columns-${theme}`, info);
      await page.getByRole("button", { name: /Changes 12 mo\./ }).click();

      // The history of one member: the commits that touched its lines, by pseudonym or name.
      await page.getByRole("button", { name: /Add/ }).first().click();
      await expect(page.getByText("Git history").first()).toBeVisible();
      await expect(page.getByText(/Add must not overflow/)).toBeVisible({ timeout: READ_MS });
      await shot(page, SHOTS, `git-history-symbol-${theme}`, info);

      // The button "All commits" opens every commit of the symbol on a screen of its own.
      await page.getByRole("button", { name: "All commits" }).click();
      await expect(
        page.getByRole("heading", { name: "Explorer · All commits of the symbol" }),
      ).toBeVisible();
      await expect(page.getByText(/Add must not overflow/)).toBeVisible({ timeout: READ_MS });
      await shot(page, SHOTS, `git-history-all-commits-${theme}`, info);
      await page.goBack();
      await expect(page.getByText(/Add must not overflow/)).toBeVisible({ timeout: READ_MS });

      // The tickets screen lists the numbers of the messages.
      await page.getByRole("button", { name: "Tickets" }).first().click();
      await expect(
        page.getByRole("heading", { name: "Explorer · Tickets to symbols" }),
      ).toBeVisible();
      const ticket = page.getByRole("button", { name: "12", exact: true });
      await expect(ticket).toBeVisible({ timeout: READ_MS });
      await ticket.click();
      await expect(page.getByText(/Add must not overflow/)).toBeVisible();
      await shot(page, SHOTS, `git-history-tickets-${theme}`, info);

      // A click on a symbol of the ticket opens the way back: its tickets and newest commits.
      await expect(page.getByText(/Symbols of 12/)).toBeVisible();
      await page.getByRole("button", { name: /Add/ }).first().click();
      await shot(page, SHOTS, `git-history-ticket-symbols-${theme}`, info);
    });
  });
}
