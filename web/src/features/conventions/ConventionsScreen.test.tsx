import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";

const rows = vi.hoisted(() => vi.fn());
const config = vi.hoisted(() => vi.fn());
const open = vi.hoisted(() => vi.fn());

vi.mock("../projects/projects", () => ({ projects: rows }));
vi.mock("../../shared/settings/ui-config", () => ({ uiConfig: config }));
vi.mock("../../shared/editor/editor", async (original) => ({
  ...(await original<object>()),
  openLink: open,
}));

import { setLanguage } from "../../shared/i18n/i18n";
import { currentPath, navigate } from "../../app/router";
import { openProject } from "../../shared/project/active";
import { pendingFocus } from "../../shared/navigation/navigation";
import { answer, fetchMock, useServerSession } from "../../tests/commands";
import { ConventionsScreen } from "./ConventionsScreen";
import { resetConventions } from "./conventions";
import { ADDRESS, RULE_ALL, SEVERITY_ALL, TAB } from "./consts";
import { setFindingFilter } from "./FindingsFilter";
import { resetRuleSettings } from "./ruleSettings";
import { showTab } from "./tab";
import type { ConventionsOut, Finding } from "./types";

useServerSession();

const SETTINGS = {
  editor: { url_template: "vscode://file/{path}:{line}", allowed_schemes: ["vscode"] },
  default_theme: "petrol",
};

function finding(over: Partial<Finding>): Finding {
  return {
    code: "CHK-104",
    description: "",
    path: "src/a.rs",
    symbol: "a::run",
    line: 10,
    end_line: 70,
    lines: 52,
    max_lines: 40,
    value: null,
    max_value: null,
    literals: null,
    duplicate_of: null,
    similarity_percent: null,
    symbol_ref: null,
    severity: "error",
    ...over,
  };
}

const ANSWER: ConventionsOut = {
  files_checked: 212,
  total: 3,
  known: 0,
  baseline_entries: 0,
  by_severity: { error: 3 },
  findings: [
    finding({}),
    finding({
      code: "CHK-102",
      path: "src/web/format.ts",
      symbol: "formatBytes",
      line: 40,
      lines: null,
      max_lines: null,
      similarity_percent: 91,
      duplicate_of: {
        path: "src/shared/size.ts",
        symbol: "shared.size.humanSize",
        line: 12,
        end_line: 30,
        symbol_ref: { id: 77, kind: "function" },
      },
    }),
    finding({
      code: "CHK-105",
      path: "src/rules/judge.rs",
      symbol: "judge_layer",
      line: 203,
      lines: null,
      max_lines: null,
      value: 19,
      max_value: 15,
    }),
  ],
  unchecked: [{ path: "docs/old.vb", code: "PRS-501" }],
  unmatched: [],
  not_checked: ["CHK-101"],
};

const RULES = {
  file_version: "1",
  rules: [
    {
      id: "CHK-101",
      code: "CHK-101",
      enabled: true,
      unit: "none",
      value: null,
      default: null,
      max: 0,
      fixed: false,
      severity: "error",
    },
    {
      id: "CHK-102",
      code: "CHK-102",
      enabled: true,
      unit: "percent",
      value: 85,
      default: 85,
      max: 100,
      fixed: false,
      severity: "error",
    },
    {
      id: "CHK-103",
      code: "CHK-103",
      enabled: true,
      unit: "none",
      value: null,
      default: null,
      max: 0,
      fixed: true,
      severity: "error",
    },
    {
      id: "CHK-104",
      code: "CHK-104",
      enabled: true,
      unit: "lines",
      value: 40,
      default: 40,
      max: 1000,
      fixed: false,
      severity: "error",
    },
    {
      id: "CHK-105",
      code: "CHK-105",
      enabled: true,
      unit: "count",
      value: 12,
      default: 15,
      max: 200,
      fixed: false,
      severity: "error",
    },
    {
      id: "CHK-106",
      code: "CHK-106",
      enabled: false,
      unit: "count",
      value: 5,
      default: 5,
      max: 50,
      fixed: false,
      severity: "error",
    },
  ],
};

function serveCheck(body: unknown = ANSWER, status = 200) {
  fetchMock.mockImplementation((path: string) =>
    Promise.resolve(
      String(path).endsWith("conventions.rules") ? answer(RULES) : answer(body, status),
    ),
  );
}

/** The table of findings, not the table of rules below it. */
const findingsTable = () => within(screen.getByRole("table", { name: "Findings of the check" }));

/** The calls of the check itself, not of the table of rules. */
const checkCalls = () =>
  fetchMock.mock.calls.filter(([path]) => String(path).endsWith("conventions.check"));

async function check() {
  fireEvent.click(screen.getByRole("button", { name: "Check now" }));
  await screen.findByText("src/a.rs");
}

beforeEach(() => {
  resetConventions();
  resetRuleSettings();
  openProject(7);
  setLanguage("en");
  config.mockReturnValue(SETTINGS);
  rows.mockReturnValue([{ id: 7, name: "app", kind: "folder", location: "/work/app" }]);
});

describe("the screen Conventions", () => {
  it("shows nothing but the button before the first check, then the numbers and the findings", async () => {
    serveCheck();
    render(() => <ConventionsScreen />);
    expect(screen.getByText(/No result yet/)).toBeInTheDocument();
    expect(checkCalls()).toHaveLength(0);
    await check();
    expect(checkCalls()[0]?.[0]).toMatch(/conventions\.check$/);
    expect(screen.getByText("212")).toBeInTheDocument();
    expect(screen.getByText("52 lines, at most 40")).toBeInTheDocument();
    expect(screen.getByText("91 % like")).toBeInTheDocument();
    expect(screen.getByText("Cognitive complexity 19, at most 15")).toBeInTheDocument();
    expect(screen.getByText(/Not checked by this check.*CHK-101/)).toBeInTheDocument();
    expect(screen.getByText("docs/old.vb PRS-501")).toBeInTheDocument();
  });

  it("marks each finding with its severity and counts errors, warnings and notes apart", async () => {
    const mixed: ConventionsOut = {
      ...ANSWER,
      by_severity: { error: 1, warning: 1, info: 1 },
      findings: [
        finding({}),
        finding({
          code: "CHK-105",
          path: "src/b.rs",
          symbol: "b::run",
          value: 19,
          max_value: 15,
          severity: "warning",
        }),
        finding({
          code: "CHK-106",
          path: "src/c.rs",
          symbol: "c::new",
          value: 9,
          max_value: 8,
          severity: "info",
        }),
      ],
    };
    serveCheck(mixed);
    render(() => <ConventionsScreen />);
    await check();
    const figures = (label: string) => screen.getByText(label).previousElementSibling;
    expect(figures("Errors")).toHaveTextContent("1");
    expect(figures("Warnings")).toHaveTextContent("1");
    expect(figures("Notes")).toHaveTextContent("1");
    const table = findingsTable();
    expect(table.getByText("Error")).toBeInTheDocument();
    expect(table.getByText("Warning")).toBeInTheDocument();
    expect(table.getByText("Note")).toBeInTheDocument();
  });

  it("counts the severities of the server, also those of findings a short list leaves out", async () => {
    serveCheck({ ...ANSWER, total: 12, by_severity: { error: 4, warning: 8 } });
    render(() => <ConventionsScreen />);
    await check();
    const figures = (label: string) => screen.getByText(label).previousElementSibling;
    expect(figures("Errors")).toHaveTextContent("4");
    expect(figures("Warnings")).toHaveTextContent("8");
    expect(figures("Notes")).toHaveTextContent("0");
  });

  it("sorts by a column, turns the order around and takes the sort away with the next presses", async () => {
    serveCheck();
    render(() => <ConventionsScreen />);
    await check();
    const places = () =>
      within(findingsTable().getAllByRole("rowgroup")[1] as HTMLElement)
        .getAllByRole("row")
        .map((row) => within(row).getAllByRole("cell")[3]?.textContent);
    expect(places()).toEqual(["src/a.rs", "src/web/format.ts", "src/rules/judge.rs"]);
    fireEvent.click(screen.getByRole("button", { name: "File" }));
    expect(places()).toEqual(["src/a.rs", "src/rules/judge.rs", "src/web/format.ts"]);
    fireEvent.click(screen.getByRole("button", { name: /File/ }));
    expect(places()).toEqual(["src/web/format.ts", "src/rules/judge.rs", "src/a.rs"]);
    // The third press takes the sort away again: the order of the server comes back.
    fireEvent.click(screen.getByRole("button", { name: /File/ }));
    expect(places()).toEqual(["src/a.rs", "src/web/format.ts", "src/rules/judge.rs"]);
  });

  it("sorts the column Function by the plain name and the column Line in file from the smallest line", async () => {
    serveCheck();
    render(() => <ConventionsScreen />);
    await check();
    const column = (index: number) => () =>
      within(findingsTable().getAllByRole("rowgroup")[1] as HTMLElement)
        .getAllByRole("row")
        .map((row) => within(row).getAllByRole("cell")[index]?.textContent);
    const functions = column(1);
    const lines = column(4);
    // `a::run` is sorted as `run`: the owner in front of the name does not count.
    expect(functions()).toEqual(["run", "formatBytes", "judge_layer"]);
    fireEvent.click(screen.getByRole("button", { name: "Function" }));
    expect(functions()).toEqual(["formatBytes", "judge_layer", "run"]);
    // A line is not a measure: the first press starts with the smallest one.
    fireEvent.click(screen.getByRole("button", { name: "Line in file" }));
    expect(lines()).toEqual(["10", "40", "203"]);
    fireEvent.click(screen.getByRole("button", { name: /Line/ }));
    expect(lines()).toEqual(["203", "40", "10"]);
    // The third press takes the sort away, which the next test relies on (the sort is kept).
    fireEvent.click(screen.getByRole("button", { name: /Line/ }));
  });

  it("shows the symbol that holds a function and sorts by it", async () => {
    serveCheck();
    render(() => <ConventionsScreen />);
    await check();
    const owners = () =>
      within(findingsTable().getAllByRole("rowgroup")[1] as HTMLElement)
        .getAllByRole("row")
        .map((row) => within(row).getAllByRole("cell")[2]?.textContent);
    // `a::run` lives in `a`; a function without an owner shows an empty cell.
    expect(owners()).toEqual(["a", "", ""]);
    fireEvent.click(screen.getByRole("button", { name: "Path" }));
    expect(owners()).toEqual(["", "", "a"]);
    fireEvent.click(screen.getByRole("button", { name: /Path/ }));
    expect(owners()).toEqual(["a", "", ""]);
    // The third press takes the sort away again, so the next tests see the order of the server.
    fireEvent.click(screen.getByRole("button", { name: /Path/ }));
    expect(owners()).toEqual(["a", "", ""]);
  });

  it("says that nothing was found and still names what was not checked", async () => {
    serveCheck({ ...ANSWER, total: 0, findings: [], unchecked: [] });
    render(() => <ConventionsScreen />);
    fireEvent.click(screen.getByRole("button", { name: "Check now" }));
    expect(await screen.findByText("No findings in 212 files.")).toBeInTheDocument();
    expect(screen.getByText(/Not checked by this check.*CHK-101/)).toBeInTheDocument();
  });

  it("hides the known findings behind a switch and says how many there are", async () => {
    const known = finding({ symbol: "old::fn", known: true });
    serveCheck({
      ...ANSWER,
      total: 4,
      known: 1,
      baseline_entries: 2,
      findings: [...ANSWER.findings, known],
    });
    render(() => <ConventionsScreen />);
    fireEvent.click(screen.getByRole("button", { name: "Check now" }));
    expect(await screen.findByText(/1 known/)).toBeInTheDocument();
    expect(findingsTable().queryByText("fn")).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("switch"));
    expect(findingsTable().getByText("fn")).toBeInTheDocument();
  });

  it("asks before it writes the baseline and checks again afterwards", async () => {
    serveCheck({ ...ANSWER, known: 0, baseline_entries: 0 });
    render(() => <ConventionsScreen />);
    fireEvent.click(screen.getByRole("button", { name: "Check now" }));
    fireEvent.click(await screen.findByRole("button", { name: /Update baseline/ }));
    const dialog = within(screen.getByRole("dialog"));
    fireEvent.click(dialog.getByRole("button", { name: /Write baseline/ }));
    await waitFor(() =>
      expect(
        fetchMock.mock.calls.some(([path]) => String(path).endsWith("conventions.baseline")),
      ).toBe(true),
    );
  });

  it("opens the file at the line of a finding in the editor of the settings", async () => {
    serveCheck();
    render(() => <ConventionsScreen />);
    await check();
    fireEvent.click(screen.getAllByRole("button", { name: "Open" })[0] as HTMLElement);
    expect(open).toHaveBeenCalledWith("vscode://file/work/app/src/a.rs:10");
  });

  it("jumps from a finding of duplicated code into the comparison of both places", async () => {
    serveCheck();
    render(() => <ConventionsScreen />);
    await check();
    const buttons = screen.getAllByRole("button", { name: "Compare" });
    expect(buttons.map((button) => (button as HTMLButtonElement).disabled)).toEqual([
      true,
      false,
      true,
    ]);
    expect(buttons[0]?.getAttribute("title")).toMatch(/CHK-102/);
    fireEvent.click(buttons[1] as HTMLElement);
    await waitFor(() => expect(currentPath()).toBe("/compare"));
    const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith("symbols.compare"));
    const body = JSON.parse(String((call?.[1] as RequestInit).body)) as Record<string, unknown>;
    expect(body["left"]).toEqual({ path: "src/web/format.ts", first_line: 40, last_line: 70 });
    expect(body["right"]).toEqual({ path: "src/shared/size.ts", first_line: 12, last_line: 30 });
  });

  it("shows the copied function as a link into the explorer, its path and the file apart", async () => {
    serveCheck();
    render(() => <ConventionsScreen />);
    await check();
    expect(screen.getByText("91 % like")).toBeTruthy();
    expect(screen.getByRole("button", { name: "humanSize" })).toBeTruthy();
    expect(screen.getByText("shared.size")).toBeTruthy();
    expect(screen.getByText("src/shared/size.ts:12")).toBeTruthy();
  });

  it("lists the lines of the single literals and opens the file at one of them", async () => {
    serveCheck({
      ...ANSWER,
      total: 1,
      findings: [
        finding({
          code: "CHK-101",
          lines: null,
          max_lines: null,
          literals: 3,
          site_lines: [14, 14, 31],
        }),
      ],
    });
    render(() => <ConventionsScreen />);
    await check();
    expect(screen.getByText("2 lines")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "31" }));
    expect(open).toHaveBeenCalledWith("vscode://file/work/app/src/a.rs:31");
  });

  it("shows no list of lines for a finding that has none", async () => {
    serveCheck();
    render(() => <ConventionsScreen />);
    await check();
    expect(findingsTable().queryByText(/ lines?$/)).toBeNull();
  });

  it("shows the function of a finding in the explorer and switches the button off without a symbol", async () => {
    serveCheck({
      ...ANSWER,
      findings: [
        finding({ symbol_ref: { id: 42, kind: "class" } }),
        finding({ path: "src/b.rs", symbol: "b::run" }),
      ],
    });
    render(() => <ConventionsScreen />);
    await check();
    const [on, off] = screen.getAllByRole("button", { name: "run" }) as HTMLElement[];
    expect(off).toBeDisabled();
    expect(off?.getAttribute("title")).toMatch(/Scan again/);
    fireEvent.click(on as HTMLElement);
    expect(pendingFocus()).toEqual({ type: 42, member: null, kind: null, line: 10 });
  });

  it("switches the open button off without an editor and says why", async () => {
    config.mockReturnValue(null);
    serveCheck();
    render(() => <ConventionsScreen />);
    await check();
    const button = screen.getAllByRole("button", { name: "Open" })[0] as HTMLElement;
    expect(button).toBeDisabled();
    expect(button.getAttribute("title")).toMatch(/editor of the settings is not available/);
  });

  it("switches the check off for a Git project and says why", () => {
    rows.mockReturnValue([{ id: 7, name: "app", kind: "git", location: "https://x.test/a.git" }]);
    render(() => <ConventionsScreen />);
    const button = screen.getByRole("button", { name: "Check now" });
    expect(button).toBeDisabled();
    expect(button.getAttribute("title")).toMatch(/Git address/);
  });

  it("says how many findings the list does not hold", async () => {
    serveCheck({ ...ANSWER, total: ANSWER.findings.length + 3 });
    render(() => <ConventionsScreen />);
    await check();
    expect(screen.getByText(/^3 more findings are not listed/)).toBeInTheDocument();
  });

  it("shows the failure of the check with its code", async () => {
    serveCheck({ code: "PRJ-101" }, 400);
    render(() => <ConventionsScreen />);
    fireEvent.click(screen.getByRole("button", { name: "Check now" }));
    expect(await screen.findByRole("alert")).toBeInTheDocument();
    expect(screen.queryByText(/No result yet/)).not.toBeInTheDocument();
  });

  it("asks the server for the Markdown text in the language of the screen and copies it", async () => {
    fetchMock.mockImplementation((path: string) =>
      Promise.resolve(
        String(path).endsWith("conventions.markdown")
          ? answer({ text: "Convention check of app: 3 findings in 212 files" })
          : String(path).endsWith("conventions.rules")
            ? answer(RULES)
            : answer(ANSWER),
      ),
    );
    const write = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal("navigator", { clipboard: { writeText: write } });
    render(() => <ConventionsScreen />);
    expect(screen.getByRole("button", { name: "Copy as Markdown" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Save as SARIF" })).toBeDisabled();
    await check();
    fireEvent.click(screen.getByRole("button", { name: "Copy as Markdown" }));
    await waitFor(() =>
      expect(write).toHaveBeenCalledWith("Convention check of app: 3 findings in 212 files"),
    );
    expect(await screen.findByRole("button", { name: "Copied" })).toBeInTheDocument();
    const call = fetchMock.mock.calls.find(([path]) =>
      String(path).endsWith("conventions.markdown"),
    );
    expect(JSON.parse(String((call?.[1] as RequestInit).body))).toMatchObject({ language: "en" });
  });

  it("saves the SARIF text the server gives as a file", async () => {
    fetchMock.mockImplementation((path: string) =>
      Promise.resolve(
        String(path).endsWith("conventions.sarif")
          ? answer({ text: '{"version":"2.1.0"}' })
          : String(path).endsWith("conventions.rules")
            ? answer(RULES)
            : answer(ANSWER),
      ),
    );
    const created = vi.fn().mockReturnValue("blob:sarif");
    vi.stubGlobal("URL", { createObjectURL: created, revokeObjectURL: vi.fn() });
    const click = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
    render(() => <ConventionsScreen />);
    await check();
    fireEvent.click(screen.getByRole("button", { name: "Save as SARIF" }));
    await waitFor(() => expect(click).toHaveBeenCalled());
    expect(created).toHaveBeenCalled();
    click.mockRestore();
  });

  it("keeps the result of a project while the screen is left, and keeps projects apart", async () => {
    serveCheck();
    const first = render(() => <ConventionsScreen />);
    await check();
    first.unmount();
    render(() => <ConventionsScreen />);
    expect(screen.getByText("src/a.rs")).toBeInTheDocument();
    expect(screen.getByText(/Checked at/)).toBeInTheDocument();
    expect(checkCalls()).toHaveLength(1);
    openProject(8);
    expect(await screen.findByText(/No result yet/)).toBeInTheDocument();
  });

  it("filters the findings by text and by rule, and resets the filter", async () => {
    serveCheck();
    render(() => <ConventionsScreen />);
    await check();
    const places = () =>
      findingsTable()
        .getAllByRole("row")
        .slice(1)
        .map((row) => within(row).getAllByRole("cell")[3]?.textContent);
    fireEvent.input(screen.getByRole("searchbox"), { target: { value: "JUDGE" } });
    expect(places()).toEqual(["src/rules/judge.rs"]);
    fireEvent.click(screen.getByRole("button", { name: "Reset filter" }));
    expect(places()).toHaveLength(3);
    fireEvent.change(screen.getByRole("combobox", { name: "Rule" }), {
      target: { value: "CHK-104" },
    });
    expect(places()).toEqual(["src/a.rs"]);
    fireEvent.input(screen.getByRole("searchbox"), { target: { value: "zzz" } });
    expect(screen.getByText("No finding matches the filter.")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Reset filter" }));
  });

  it("filters the findings by severity, lists only the severities that occur, and keeps it in the address", async () => {
    serveCheck({
      ...ANSWER,
      findings: [
        finding({}),
        finding({ code: "CHK-105", path: "src/b.rs", symbol: "b::run", severity: "warning" }),
        finding({ code: "CHK-106", path: "src/c.rs", symbol: "c::run", severity: "info" }),
      ],
    });
    render(() => <ConventionsScreen />);
    await check();
    const places = () =>
      findingsTable()
        .getAllByRole("row")
        .slice(1)
        .map((row) => within(row).getAllByRole("cell")[3]?.textContent);
    const choice = screen.getByRole("combobox", { name: "Severity" });
    expect(
      within(choice)
        .getAllByRole("option")
        .map((option) => option.textContent),
    ).toEqual(["All severities", "Error", "Note", "Warning"]);
    fireEvent.change(choice, { target: { value: "warning" } });
    expect(places()).toEqual(["src/b.rs"]);
    expect(new URLSearchParams(window.location.search).get(ADDRESS.severity)).toBe("warning");
    fireEvent.click(screen.getByRole("button", { name: "Reset filter" }));
    expect(places()).toHaveLength(3);
  });

  it("finds the filter again after going away and back (ADR 0157)", async () => {
    serveCheck();
    const first = render(() => <ConventionsScreen />);
    await check();
    fireEvent.input(screen.getByRole("searchbox"), { target: { value: "JUDGE" } });
    expect(new URLSearchParams(window.location.search).get(ADDRESS.text)).toBe("JUDGE");
    first.unmount();
    // A page that opens again knows only the address, not the signals of before.
    setFindingFilter({ text: "", rule: RULE_ALL, severity: SEVERITY_ALL });
    render(() => <ConventionsScreen />);
    expect(screen.getByRole("searchbox")).toHaveValue("JUDGE");
  });

  it("shows the rules in their own tab, apart from the result of the check", async () => {
    serveCheck();
    showTab(TAB.check);
    render(() => <ConventionsScreen />);
    const rules = () => screen.queryByRole("table", { name: "Rules of the convention check" });
    expect(screen.getByRole("tab", { name: "Check" })).toHaveAttribute("aria-selected", "true");
    expect(screen.getByRole("button", { name: "Check now" })).toBeInTheDocument();
    expect(rules()).toBeNull();
    fireEvent.click(screen.getByRole("tab", { name: "Rules and limits" }));
    await waitFor(() => expect(rules()).toBeInTheDocument());
    expect(screen.queryByRole("button", { name: "Check now" })).toBeNull();
    fireEvent.click(screen.getByRole("tab", { name: "Check" }));
    expect(rules()).toBeNull();
    expect(screen.getByRole("button", { name: "Check now" })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("tab", { name: "Rules and limits" }));
    openProject(8);
    await waitFor(() =>
      expect(screen.getByRole("tab", { name: "Check" })).toHaveAttribute("aria-selected", "true"),
    );
  });

  it("asks for a project first", () => {
    openProject(null as unknown as number);
    render(() => <ConventionsScreen />);
    expect(screen.getByText(/Pick a project first/)).toBeInTheDocument();
  });
});
