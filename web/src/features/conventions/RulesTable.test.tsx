import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";

const rows = vi.hoisted(() => vi.fn());
vi.mock("../projects/projects", () => ({ projects: rows }));

import { setLanguage } from "../../shared/i18n/i18n";
import { openProject } from "../../shared/project/active";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { resetRuleSettings } from "./ruleSettings";
import { RulesTable } from "./RulesTable";

useServerSession();

const rule = (id: string, over: object) => ({
  id,
  code: id.split(".")[0],
  enabled: true,
  unit: "none",
  value: null,
  default: null,
  max: 0,
  fixed: false,
  severity: "error",
  ...over,
});

const RULES = {
  file_version: "7",
  allowed_numbers: ["0", "1"],
  allowed_strings: [""],
  default_allowed_numbers: ["0", "1"],
  default_allowed_strings: [""],
  rules: [
    rule("CHK-101", {}),
    rule("CHK-103", { fixed: true }),
    rule("CHK-104", { unit: "lines", value: 40, default: 40, max: 1000 }),
    rule("CHK-105", { unit: "count", value: 12, default: 15, max: 200 }),
    rule("CHK-106", { unit: "count", value: 5, default: 5, max: 50, enabled: false }),
    rule("CHK-106.constructor", { unit: "count", value: 6, default: 5, max: 50, enabled: false }),
  ],
};

function serveRules(extra: Record<string, () => Response> = {}) {
  serve({
    "conventions.rules": () => answer(RULES),
    "conventions.set": () => answer({ changed: 1 }),
    ...extra,
  });
}

const rowOf = (code: string) =>
  screen.getByRole("row", { name: new RegExp(`${code}(?!.*constructor)`) });

beforeEach(() => {
  resetRuleSettings();
  openProject(7);
  setLanguage("en");
  rows.mockReturnValue([{ id: 7, name: "app", kind: "folder", location: "/work/app" }]);
});

/** Presses Save in the dialog and expects `conventions.set` to carry these changes. */
async function saveAndExpect(dialog: HTMLElement, changes: object[], button = "Save") {
  fireEvent.click(within(dialog).getByRole("button", { name: button }));
  await waitFor(() => expect(bodyOf("conventions.set")).toBeTruthy());
  expect(bodyOf("conventions.set")).toMatchObject({ changes });
}

describe("the table of convention rules", () => {
  it("changes the limit of constructors in a row of its own, with its own name", async () => {
    serveRules();
    render(() => <RulesTable project={7} />);
    fireEvent.click(
      await screen.findByRole("button", { name: "Change the limit of CHK-106 (constructors)" }),
    );
    const dialog = await screen.findByRole("dialog", { name: "CHK-106 (constructors): limit" });
    expect(within(dialog).getByText(/A constructor may have at most/)).toBeInTheDocument();
    fireEvent.input(within(dialog).getByRole("textbox"), { target: { value: "8" } });
    await saveAndExpect(dialog, [{ id: "CHK-106.constructor", enabled: false, value: 8 }]);
  });

  it("sends the id of the constructor row when its switch is pressed", async () => {
    serveRules();
    render(() => <RulesTable project={7} />);
    fireEvent.click(
      await screen.findByRole("switch", { name: "Rule CHK-106 (constructors) on or off" }),
    );
    await waitFor(() => expect(bodyOf("conventions.set")).toBeTruthy());
    expect(bodyOf("conventions.set")).toMatchObject({
      changes: [{ id: "CHK-106.constructor", enabled: true }],
    });
    expect(screen.getByRole("switch", { name: "Rule CHK-106 on or off" })).not.toBeChecked();
  });

  it("lists every rule with what it checks and its limit, and marks a changed limit", async () => {
    serveRules();
    render(() => <RulesTable project={7} />);
    expect(await screen.findByText("Rules and limits")).toBeInTheDocument();
    expect(await screen.findByText("40 lines")).toBeInTheDocument();
    expect(screen.getByText("12")).toHaveAttribute("title", "Not the default, which is 15.");
    expect(screen.getByText("5")).not.toHaveAttribute("title");
    expect(screen.getByText(/Literals are not allowed in code/)).toBeInTheDocument();
    const off = within(rowOf("CHK-106")).getByRole("switch");
    expect(off).not.toBeChecked();
  });

  it("shows the severity of a rule and writes a new one at once, also for the layer rule", async () => {
    serveRules();
    render(() => <RulesTable project={7} />);
    const choice = await screen.findByRole("combobox", { name: "Severity of rule CHK-105" });
    expect(choice).toHaveValue("error");
    // The choices are in alphabetical order, like every dropdown.
    expect(
      within(choice)
        .getAllByRole("option")
        .map((option) => option.textContent),
    ).toEqual(["Error", "Note", "Warning"]);
    fireEvent.change(choice, { target: { value: "warning" } });
    await waitFor(() => expect(bodyOf("conventions.set")).toBeTruthy());
    expect(bodyOf("conventions.set")).toEqual({
      project: 7,
      file_version: "7",
      changes: [{ id: "CHK-105", enabled: true, severity: "warning" }],
    });
    // The layer rule has a severity like the others; only its switch follows the layers.
    expect(screen.getByRole("combobox", { name: "Severity of rule CHK-103" })).toBeEnabled();
  });

  it("writes a switch at once and keeps the limit as it is", async () => {
    serveRules();
    render(() => <RulesTable project={7} />);
    fireEvent.click(
      await within(await screen.findByRole("row", { name: /CHK-105/ })).findByRole("switch"),
    );
    await waitFor(() =>
      expect(fetchMock.mock.calls.some(([p]) => String(p).endsWith("conventions.set"))).toBe(true),
    );
    expect(bodyOf("conventions.set")).toEqual({
      project: 7,
      file_version: "7",
      changes: [{ id: "CHK-105", enabled: false }],
    });
  });

  it("writes the allowed numbers and texts of the literal rule and refuses a wrong number", async () => {
    serveRules({
      "conventions.rules": () =>
        answer({ ...RULES, allowed_numbers: ["0", "1", "2"], allowed_strings: ["", "utf-8"] }),
    });
    render(() => <RulesTable project={7} />);
    expect(await screen.findByText("5 allowed")).toBeInTheDocument();
    fireEvent.click(
      await screen.findByRole("button", {
        name: "Change the allowed numbers and texts of CHK-101",
      }),
    );
    const dialog = await screen.findByRole("dialog", {
      name: "CHK-101: allowed numbers and texts",
    });
    const [numbers, strings] = within(dialog).getAllByRole("textbox") as HTMLTextAreaElement[];
    // the standard values are in the fields and can be taken out
    expect(numbers?.value).toBe("0\n1\n2");
    expect(strings?.value).toBe('""\nutf-8');
    fireEvent.input(numbers as HTMLElement, { target: { value: "2\n-1\n2\nabc" } });
    expect(within(dialog).getByRole("alert")).toHaveTextContent("These are no numbers: abc.");
    expect(within(dialog).getByRole("button", { name: "Save" })).toBeDisabled();
    fireEvent.input(numbers as HTMLElement, { target: { value: "2\n-1\n2\n100" } });
    fireEvent.input(strings as HTMLElement, { target: { value: '/\n\n/\n""' } });
    await saveAndExpect(dialog, [
      {
        id: "CHK-101",
        enabled: true,
        allowed_numbers: ["2", "-1", "100"],
        allowed_strings: ["/", ""],
      },
    ]);
  });

  it("puts the standard values back with the button Back to the default", async () => {
    serveRules({
      "conventions.rules": () => answer({ ...RULES, allowed_numbers: ["2"], allowed_strings: [] }),
    });
    render(() => <RulesTable project={7} />);
    fireEvent.click(
      await screen.findByRole("button", {
        name: "Change the allowed numbers and texts of CHK-101",
      }),
    );
    const dialog = await screen.findByRole("dialog", {
      name: "CHK-101: allowed numbers and texts",
    });
    await saveAndExpect(
      dialog,
      [
        {
          id: "CHK-101",
          enabled: true,
          allowed_numbers: ["0", "1"],
          allowed_strings: [""],
        },
      ],
      "Back to the default",
    );
  });

  it("locks the layer rule and a rule without a limit, and says why", async () => {
    serveRules();
    render(() => <RulesTable project={7} />);
    const layers = await screen.findByRole("row", { name: /CHK-103/ });
    expect(within(layers).getByRole("switch")).toHaveAttribute("aria-disabled", "true");
    expect(within(layers).getByRole("switch")).toHaveAttribute(
      "title",
      expect.stringContaining("Layers"),
    );
    const pen = within(layers).getByRole("button", { name: "Change the limit of CHK-103" });
    expect(pen).toBeDisabled();
    expect(pen).toHaveAttribute("title", expect.stringContaining("Layers"));
    // the literal rule has no limit but lists of allowed values, so its pen works
    expect(
      within(rowOf("CHK-101")).getByRole("button", {
        name: "Change the allowed numbers and texts of CHK-101",
      }),
    ).toBeEnabled();
  });

  it("changes a limit in the dialog with a preview of the findings, and saves it", async () => {
    serveRules({ "conventions.preview": () => answer({ now: 2, then: 9 }) });
    render(() => <RulesTable project={7} />);
    fireEvent.click(await screen.findByRole("button", { name: "Change the limit of CHK-105" }));
    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByText(/cognitive complexity of a function/)).toBeInTheDocument();
    const input = within(dialog).getByRole("textbox");
    fireEvent.input(input, { target: { value: "10" } });
    expect(await within(dialog).findByText(/finds 9 instead of 2 \(7 more\)/)).toBeInTheDocument();
    expect(bodyOf("conventions.preview")).toEqual({ project: 7, id: "CHK-105", value: 10 });
    fireEvent.click(within(dialog).getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(bodyOf("conventions.set").changes).toEqual([
      { id: "CHK-105", enabled: true, value: 10 },
    ]);
  });

  it("refuses a limit out of range and goes back to the default with its button", async () => {
    serveRules();
    render(() => <RulesTable project={7} />);
    fireEvent.click(await screen.findByRole("button", { name: "Change the limit of CHK-105" }));
    const dialog = await screen.findByRole("dialog");
    fireEvent.input(within(dialog).getByRole("textbox"), { target: { value: "0" } });
    expect(within(dialog).getByRole("alert")).toHaveTextContent("from 1 to 200");
    expect(within(dialog).getByRole("button", { name: "Save" })).toBeDisabled();
    fireEvent.click(within(dialog).getByRole("button", { name: "Back to the default" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(bodyOf("conventions.set").changes).toEqual([
      { id: "CHK-105", enabled: true, reset: true },
    ]);
  });

  it("shows the failure of a save with its code", async () => {
    serveRules({ "conventions.set": () => answer({ code: "CFG-106" }, 409) });
    render(() => <RulesTable project={7} />);
    fireEvent.click(
      await within(await screen.findByRole("row", { name: /CHK-105/ })).findByRole("switch"),
    );
    expect(await screen.findByRole("alert")).toBeInTheDocument();
  });

  it("sorts by the limit, and offers nothing for a Git project", async () => {
    serveRules();
    const view = render(() => <RulesTable project={7} />);
    await screen.findByText("40 lines");
    fireEvent.click(screen.getByRole("button", { name: /Limit/ }));
    const first = screen.getAllByRole("row")[1] as HTMLElement;
    expect(first).toHaveTextContent("CHK-104");
    view.unmount();
    rows.mockReturnValue([{ id: 7, name: "app", kind: "git", location: "https://x/y.git" }]);
    resetRuleSettings();
    render(() => <RulesTable project={7} />);
    expect(screen.getByText(/has no folder/)).toBeInTheDocument();
  });
});
