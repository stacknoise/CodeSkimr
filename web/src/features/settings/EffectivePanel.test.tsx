import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { ConfigSourcesPanel, EffectivePanel } from "./EffectivePanel";
import { closeProject, openProject } from "../../shared/project/active";
import { setLanguage } from "../../shared/i18n/i18n";
import { setEffectiveSearch } from "./effective";
import type { EffectiveSettings } from "./effective";

const LISTING: EffectiveSettings = {
  user_file: { path: "/home/me/config.toml", found: true },
  installed_memory_mb: null,
  overrides: ["level2.timeout_seconds=1800"],
  settings: [
    {
      key: "scan.max_workers",
      value: "2",
      origin: "user",
      hidden: false,
      default: "0",
      edit: "scan",
      pending: null,
    },
    {
      key: "scan.excluded_folders",
      value: '["bin", ".git"]',
      origin: "default",
      hidden: false,
      default: "0",
      edit: "scan",
      pending: null,
    },
    {
      key: "level2.enabled",
      value: "true",
      origin: "user",
      hidden: false,
      default: "false",
      edit: "locked",
      pending: null,
    },
    {
      key: "level2.timeout_seconds",
      value: "1800",
      origin: "cli",
      hidden: false,
      default: "600",
      edit: "cli",
      pending: null,
    },
    {
      key: "ui.default_theme",
      value: '"petrol"',
      origin: "default",
      hidden: false,
      default: "0",
      edit: "scan",
      pending: null,
    },
    {
      key: "server.port",
      value: "7421",
      origin: "default",
      hidden: false,
      default: "7421",
      edit: "locked",
      pending: null,
    },
  ],
};

useServerSession();

beforeEach(() => setEffectiveSearch(""));

async function shown() {
  serve({ "settings.effective": () => answer(LISTING) });
  render(() => <EffectivePanel />);
  await screen.findByText("scan.max_workers");
}

/** Shows the panel for a value that is saved and waits for the next start. */
function renderPending() {
  serve({
    "settings.effective": () =>
      answer({
        ...LISTING,
        settings: [{ ...LISTING.settings[0]!, edit: "start", pending: "500" }],
      }),
  });
  render(() => <EffectivePanel />);
}

describe("EffectivePanel", () => {
  it("shows each value in words with the layer that set it", async () => {
    await shown();
    expect(screen.getByText("bin, .git")).toBeInTheDocument();
    expect(screen.getByText("petrol")).toBeInTheDocument();
    expect(screen.getByText("on")).toBeInTheDocument();
    expect(screen.getByText("1800 s")).toBeInTheDocument();
    expect(screen.getByText("Command line")).toBeInTheDocument();
    expect(screen.getAllByText("config.toml")).toHaveLength(2);
    expect(screen.getByText("6 of 6 settings shown")).toBeInTheDocument();
  });

  it("sorts the groups alphabetically in the language of the screen and the keys inside a group", async () => {
    await shown();
    const headings = () =>
      screen
        .getAllByRole("columnheader", { name: /./ })
        .filter((head) => head.getAttribute("scope") === "colgroup");
    expect(headings().map((head) => head.textContent)).toEqual([
      "Interface",
      "Level 2",
      "Local server",
      "Scan",
    ]);
    const keys = screen
      .getAllByText(/^scan\./)
      .map((cell) => /^scan\.[a-z_]+/u.exec(cell.textContent ?? "")?.[0]);
    expect(keys).toEqual(["scan.excluded_folders", "scan.max_workers"]);
    setLanguage("de");
    expect(headings().map((head) => head.textContent)).toEqual([
      "Lokaler Server",
      "Oberfläche",
      "Scan",
      "Stufe 2",
    ]);
    setLanguage("en");
  });

  it("names the file that was read and the flags of the start", async () => {
    serve({ "settings.effective": () => answer(LISTING) });
    render(() => <ConfigSourcesPanel />);
    await screen.findByText("/home/me/config.toml");
    expect(screen.getByText("/home/me/config.toml")).toBeInTheDocument();
    expect(screen.getByText("--set level2.timeout_seconds=1800")).toBeInTheDocument();
  });

  it("narrows the list by search and to the values that differ from the default", async () => {
    await shown();
    setEffectiveSearch("port");
    expect(await screen.findByText("server.")).toBeInTheDocument();
    expect(screen.queryByText("scan.max_workers")).toBeNull();
    setEffectiveSearch("");
    fireEvent.click(
      screen.getByRole("switch", { name: "Only values that differ from the default" }),
    );
    expect(screen.queryByText("server.port")).toBeNull();
    expect(screen.getByText("3 of 6 settings shown")).toBeInTheDocument();
  });

  it("finds a parameter by a word of its explanation and marks the hits", async () => {
    await shown();
    setEffectiveSearch("threads analyse");
    const hits = await screen.findAllByText(/threads|analyse/u, { selector: "mark" });
    expect(hits.length).toBe(2);
    expect(screen.queryByText("server.")).toBeNull();
    expect(screen.getByText("1 of 6 settings shown")).toBeInTheDocument();
  });

  it("hides a group without a hit", async () => {
    await shown();
    setEffectiveSearch("zzz");
    expect(await screen.findByText("No setting matches.")).toBeInTheDocument();
  });

  it("greys out the change button of a value that is locked or set by a flag, with the reason", async () => {
    await shown();
    const buttons = screen.getAllByRole("button", { name: "Change" });
    expect(buttons).toHaveLength(6);
    const locked = buttons.filter((button) => (button as HTMLButtonElement).disabled);
    expect(locked.map((button) => button.getAttribute("title"))).toEqual([
      "Security relevant: only in the configuration file",
      "Set with --set at the start, the command line wins",
      "Security relevant: only in the configuration file",
    ]);
  });

  it("saves a new number from the dialog and reads the settings again", async () => {
    let value = "2";
    serve({
      "settings.effective": () =>
        answer({
          ...LISTING,
          settings: [{ ...LISTING.settings[0]!, value, origin: "ui" }],
        }),
      "ui_settings.set_value": () => {
        value = "5";
        return answer({ indexer_memory_mb: {} });
      },
    });
    render(() => <EffectivePanel />);
    await waitFor(() => expect(screen.getAllByRole("button", { name: "Change" })).toHaveLength(1));
    fireEvent.click(screen.getByRole("button", { name: "Change" }));
    const field = screen.getByLabelText("New value");
    expect(screen.getByText("Applies from the next scan")).toBeInTheDocument();
    fireEvent.input(field, { target: { value: "5" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(screen.getByText("5")).toBeInTheDocument();
    const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith("set_value"))!;
    expect(JSON.parse((call[1] as RequestInit).body as string)).toEqual({
      key: "scan.max_workers",
      value: 5,
    });
  });

  /** The body of the last request that saved a value. */
  function savedBody(): unknown {
    const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith("set_value"))!;
    return JSON.parse((call[1] as RequestInit).body as string);
  }

  it("offers the languages of a header file as a dropdown and saves the chosen word", async () => {
    serve({
      "settings.effective": () =>
        answer({
          ...LISTING,
          settings: [
            {
              key: "scan.header_language",
              value: '"auto"',
              origin: "default",
              hidden: false,
              default: '"auto"',
              edit: "scan",
              pending: null,
            },
          ],
        }),
      "ui_settings.set_value": () => answer({ indexer_memory_mb: {} }),
    });
    render(() => <EffectivePanel />);
    await screen.findByText("scan.header_language");
    fireEvent.click(screen.getByRole("button", { name: "Change" }));
    const field = screen.getByLabelText("New value");
    expect(field).toHaveValue("auto");
    expect(
      within(field)
        .getAllByRole("option")
        .map((option) => option.textContent),
    ).toEqual(["Automatic, by the project", "C", "C++"]);
    fireEvent.change(field, { target: { value: "cpp" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(savedBody()).toEqual({ key: "scan.header_language", value: "cpp" });
  });

  const LIST_ROW = {
    key: "conventions.test_patterns",
    value: '["**/*.testing.ts", "**/fixtures/**"]',
    origin: "default" as const,
    hidden: false,
    default: "[]",
    edit: "scan" as const,
    pending: null,
  };

  function serveList(refuse: string | null) {
    serve({
      "settings.effective": () => answer({ ...LISTING, settings: [LIST_ROW] }),
      "ui_settings.set_value": () =>
        refuse === null ? answer({ indexer_memory_mb: {} }) : answer({ code: refuse }, 400),
    });
  }

  it("edits a list with one entry per line and saves it without empty lines and repeats", async () => {
    serveList(null);
    render(() => <EffectivePanel />);
    await screen.findByText("conventions.test_patterns");
    fireEvent.click(screen.getByRole("button", { name: "Change" }));
    const field = screen.getByLabelText("New value");
    expect(field).toHaveValue("**/*.testing.ts\n**/fixtures/**");
    expect(screen.getByText(/One entry per line/)).toBeInTheDocument();
    fireEvent.input(field, {
      target: { value: "**/*.testing.ts\n\n  src/*_helpers.py \n**/*.testing.ts" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith("set_value"))!;
    expect(JSON.parse((call[1] as RequestInit).body as string)).toEqual({
      key: "conventions.test_patterns",
      value: ["**/*.testing.ts", "src/*_helpers.py"],
    });
  });

  /** Opens the dialog of the list with `preview` as the answer of the server; with `null` no
   * project is open. */
  async function openListDialog(preview: unknown): Promise<void> {
    if (preview !== null) {
      openProject(1);
    }
    serve({
      "settings.effective": () => answer({ ...LISTING, settings: [LIST_ROW] }),
      "settings.list_preview": () => answer(preview),
    });
    render(() => <EffectivePanel />);
    await screen.findByText("conventions.test_patterns");
    fireEvent.click(screen.getByRole("button", { name: "Change" }));
  }

  it("greys the preview of a list out and says why while no project is open", async () => {
    await openListDialog(null);
    const reason = screen.getByText(/preview needs an open project/);
    expect(reason).toHaveAttribute("title", reason.textContent ?? "");
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("list_preview"))).toBe(
      false,
    );
  });

  it("shows the files each entry of the draft matches in the newest scan", async () => {
    await openListDialog({
      files: 40,
      entries: [
        { entry: "**/*.testing.ts", valid: true, count: 3, samples: ["a/x.testing.ts"] },
        { entry: "[bad", valid: false, count: 0, samples: [] },
        { entry: "none/*", valid: true, count: 0, samples: [] },
      ],
    });
    expect(await screen.findByText("a/x.testing.ts")).toBeInTheDocument();
    expect(screen.getByText("… 2 more")).toBeInTheDocument();
    expect(screen.getByText("no valid glob")).toBeInTheDocument();
    expect(screen.getByText("no file matches")).toBeInTheDocument();
    const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith("list_preview"))!;
    expect(JSON.parse((call[1] as RequestInit).body as string)).toMatchObject({
      project: 1,
      key: "conventions.test_patterns",
      entries: ["**/*.testing.ts", "**/fixtures/**"],
    });
    closeProject(1);
  });

  it("says that a project without a scan has nothing to preview", async () => {
    await openListDialog({ files: 0, entries: [] });
    expect(await screen.findByText(/no scan yet/)).toBeInTheDocument();
    closeProject(1);
  });

  /** Opens the dialog of the list, saves it unchanged and returns the alert the refusal shows. */
  async function refusedWith(code: string): Promise<HTMLElement> {
    serveList(code);
    render(() => <EffectivePanel />);
    await screen.findByText("conventions.test_patterns");
    fireEvent.click(screen.getByRole("button", { name: "Change" }));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    return screen.findByRole("alert");
  }

  it("names the registered text when the configuration refuses a list, and keeps the dialog open", async () => {
    expect(await refusedWith("CFG-101")).toHaveTextContent("CFG-101");
    expect(screen.getByRole("dialog")).toBeInTheDocument();
  });

  it("says that an entry of a list was refused when the request itself is invalid", async () => {
    expect(await refusedWith("API-101")).toHaveTextContent(/at least one entry is not valid/);
  });

  it("explains in the dialog what the parameter does", async () => {
    await shown();
    const row = screen.getByText("scan.max_workers").closest("tr")!;
    fireEvent.click(within(row).getByRole("button", { name: "Change" }));
    expect(
      within(screen.getByRole("dialog")).getByText(
        /Most threads that analyse files at the same time/,
      ),
    ).toBeInTheDocument();
  });

  it("warns in the dialog of a memory limit above the installed memory, and only there", async () => {
    const memory = { ...LISTING.settings[0]!, key: "scan.max_memory_mb", value: "2048" };
    serve({
      "settings.effective": () =>
        answer({
          ...LISTING,
          installed_memory_mb: 16384,
          settings: [memory, LISTING.settings[0]!],
        }),
    });
    render(() => <EffectivePanel />);
    await waitFor(() => expect(screen.getAllByRole("button", { name: "Change" })).toHaveLength(2));
    const row = screen.getByText("scan.max_memory_mb").closest("tr")!;
    fireEvent.click(within(row).getByRole("button", { name: "Change" }));
    const note = /More than the 16,384 MB of memory/;
    expect(screen.queryByText(note)).toBeNull();
    fireEvent.input(screen.getByLabelText("New value"), { target: { value: "204800" } });
    expect(screen.getByText(note)).toBeInTheDocument();
  });

  it("refuses an entry that is no whole number without asking the server", async () => {
    await shown();
    fireEvent.click(screen.getAllByRole("button", { name: "Change" })[0]!);
    fireEvent.input(screen.getByLabelText("New value"), { target: { value: "many" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("whole number");
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("set_value"))).toBe(false);
  });

  it("shows the registered text when the server refuses the value", async () => {
    serve({
      "settings.effective": () => answer(LISTING),
      "ui_settings.set_value": () => answer({ code: "CFG-101" }, 400),
    });
    render(() => <EffectivePanel />);
    await screen.findByText("scan.max_workers");
    fireEvent.click(screen.getAllByRole("button", { name: "Change" })[0]!);
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.getByRole("alert")).toBeInTheDocument());
    expect(screen.getByRole("dialog")).toBeInTheDocument();
  });

  it("offers the saved value and Back to default for a value that waits for the next start", async () => {
    renderPending();
    await waitFor(() => expect(screen.getAllByRole("button", { name: "Change" })).toHaveLength(1));
    fireEvent.click(screen.getByRole("button", { name: "Change" }));
    expect(screen.getByLabelText("New value")).toHaveValue("500");
    expect(screen.getByRole("button", { name: "Back to default" })).toBeEnabled();
  });

  it("notes a value that is saved and waits for the next start", async () => {
    renderPending();
    expect(
      await screen.findByText("Saved: 500, applies from the next start of the app"),
    ).toBeInTheDocument();
  });

  it("never shows the value of a hidden setting", async () => {
    serve({
      "settings.effective": () =>
        answer({
          ...LISTING,
          settings: [
            {
              key: "x.api_token",
              value: "",
              origin: "user",
              hidden: true,
              default: "",
              edit: "locked",
              pending: null,
            },
          ],
        }),
    });
    render(() => <EffectivePanel />);
    expect(await screen.findByText("hidden")).toBeInTheDocument();
  });

  it("says so when the settings cannot be loaded", async () => {
    serve({});
    render(() => <EffectivePanel />);
    await waitFor(() => expect(screen.getByRole("alert")).toBeInTheDocument());
  });

  it("says so on the tab Info when the configuration file cannot be read", async () => {
    serve({});
    render(() => <ConfigSourcesPanel />);
    await waitFor(() => expect(screen.getByRole("alert")).toBeInTheDocument());
  });
});
