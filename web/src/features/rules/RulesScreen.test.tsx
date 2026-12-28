import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
vi.mock("../projects/languages", () => ({ projectLanguages: () => ["csharp", "typescript"] }));

import { notifyDataChanged, resetDataVersions } from "../../shared/live/dataVersion";
import { MERGE_MS } from "../../shared/live/consts";
import { graphLevel, wantedLayer } from "../graph/graph";
import { setLanguage } from "../../shared/i18n/i18n";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, useServerSession } from "../../tests/commands";
import { pendingFocus } from "../../shared/navigation/navigation";
import { SLOW_LOAD_DELAY_MS } from "../../shared/ui/consts";
import { resetRules } from "./rules";
import { RulesScreen } from "./RulesScreen";
import type { RuleOut, RulesOut, SymbolRef, ViolationOut } from "./types";

useServerSession();

beforeEach(() => {
  resetRules();
  openProject(1);
  setLanguage("en");
});

function violation(index: number, old: boolean): ViolationOut {
  return {
    from: `Shop.Reports.Job${index}.Run`,
    to: "Shop.Checkout.Cart.Total",
    from_layer: null,
    to_layer: null,
    old,
    places: [
      { path: `Reports/Job${index}.cs`, line: 18, column: 5 },
      { path: `Reports/Job${index}.cs`, line: 31, column: 9 },
      { path: `Reports/Job${index}.cs`, line: 40, column: 9 },
    ],
    ring: null,
    from_symbol: { id: 100 + index, kind: "class" },
    to_symbol: null,
  };
}

/** The rule that forbids cycles, with one ring whose weakest edge starts at `symbol`. */
function cycleRule(symbol: SymbolRef | null): RuleOut {
  return {
    id: "cycles",
    kind: "cycles",
    from: "",
    to: "",
    internal: [],
    reason: null,
    allowed: [],
    new: 1,
    violations: [
      {
        from: "Shop.Data",
        from_layer: null,
        to_layer: null,
        to: "Shop.Api",
        old: false,
        places: [{ path: "Data/R.cs", line: 6, column: 5 }],
        ring: {
          chain: ["Shop.Data", "Shop.Api", "Shop.Data"],
          chain_symbols: [symbol, { id: 8, kind: "namespace" }, symbol],
          resolution_edges: 1,
        },
        from_symbol: symbol,
        to_symbol: null,
      },
    ],
  };
}

const ANSWER: RulesOut = {
  scanned: true,
  holdable: true,
  cycles: false,
  held_on: "2026-11-26",
  file_version: "5",
  resolved: 1,
  old: 4,
  new: 1,
  rules: [
    {
      id: "layers",
      kind: "layers",
      from: "",
      to: "",
      internal: [],
      reason: null,
      allowed: [
        { layer: "Api", may_use: ["Domain"] },
        { layer: "Data", may_use: [] },
      ],
      new: 0,
      violations: [],
    },
    {
      id: "forbid:Shop.Reports>Shop.Checkout",
      kind: "forbid",
      from: "Shop.Reports",
      to: "Shop.Checkout",
      internal: [],
      reason: null,
      allowed: [],
      new: 1,
      violations: [violation(1, false), violation(2, true), violation(3, true), violation(4, true)],
    },
    {
      id: "public_api:Shop.Data",
      kind: "public_api",
      from: "Shop.Data",
      to: "",
      internal: ["Shop.Data.Internal"],
      reason: null,
      allowed: [],
      new: 0,
      violations: [],
    },
  ],
};

function serve(data: Partial<RulesOut> = {}) {
  fetchMock.mockImplementation(() => Promise.resolve(answer({ ...ANSWER, ...data })));
}

describe("RulesScreen", () => {
  it("shows the numbers, the broken rule with its first violations and the kept rule", async () => {
    serve();
    render(() => <RulesScreen />);
    expect(
      await screen.findByText("Ban: Shop.Reports must not use Shop.Checkout"),
    ).toBeInTheDocument();
    expect(screen.getByText("1 fail the CI")).toBeInTheDocument();
    expect(screen.getByText("4 in the baseline of 2026-11-26")).toBeInTheDocument();
    expect(screen.getByText("1 resolved")).toBeInTheDocument();
    expect(screen.getByText("Shop.Reports.Job1.Run")).toBeInTheDocument();
    expect(screen.queryByText("Shop.Reports.Job4.Run")).not.toBeInTheDocument();
    expect(screen.getAllByText("Reports/Job1.cs:18, Reports/Job1.cs:31, …")).toHaveLength(1);
    expect(screen.getByText("1 new")).toBeInTheDocument();
    expect(screen.getByText("3 known")).toBeInTheDocument();
    expect(screen.getByText("Only through the public interface")).toBeInTheDocument();
    expect(screen.getAllByText("kept")).toHaveLength(2);
    expect(screen.getByText("Shop.Data.Internal.* only within Shop.Data")).toBeInTheDocument();
  });

  it("asks for the violations of one language", async () => {
    serve();
    render(() => <RulesScreen />);
    await screen.findByText("Ban: Shop.Reports must not use Shop.Checkout");
    fireEvent.change(screen.getByLabelText("Language"), { target: { value: "csharp" } });
    await vi.waitFor(() => {
      const languages = fetchMock.mock.calls
        .filter(([path]) => String(path).endsWith("rules.show"))
        .map(([, init]) => JSON.parse(init.body).language);
      expect(languages.at(-1)).toBe("csharp");
    });
  });

  it("shows how many references each rule judged and how many it left out as presumed", async () => {
    fetchMock.mockImplementation((path: string) =>
      Promise.resolve(
        path.endsWith("rules.coverage")
          ? answer({
              rules: [
                { id: "forbid:Shop.Reports>Shop.Checkout", checked: 30, uncertain: 10 },
                { id: "public_api:Shop.Data", checked: 8, uncertain: 0 },
              ],
            })
          : answer(ANSWER),
      ),
    );
    render(() => <RulesScreen />);
    expect(await screen.findByText("30 judged, 10 presumed")).toBeInTheDocument();
    expect(screen.getByText("all 8 judged")).toBeInTheDocument();
    expect(screen.getAllByRole("img", { name: /Certain references: / })[0]).toBeInTheDocument();
  });

  it("lists the possible violations apart, marked as not counted, with the rule they would break", async () => {
    fetchMock.mockImplementation((path: string) =>
      Promise.resolve(
        path.endsWith("rules.possible")
          ? answer({
              scanned: true,
              violations: [
                {
                  rule: "forbid:Shop.Reports>Shop.Checkout",
                  kind: "forbid",
                  from: "Reports.build_report",
                  to: "Audit.write_audit",
                  places: [{ path: "Reports/Build.cs", line: 12, column: 3 }],
                },
              ],
            })
          : answer(ANSWER),
      ),
    );
    render(() => <RulesScreen />);
    const box = await screen.findByRole("region", { name: "Possible violations" });
    expect(box).toHaveTextContent("not counted");
    expect(box).toHaveTextContent("Reports.build_report");
    expect(box).toHaveTextContent("Audit.write_audit");
    expect(box).toHaveTextContent("Rule “Ban: Shop.Reports must not use Shop.Checkout”");
    expect(box).toHaveTextContent("1 place");
    expect(box).toHaveTextContent("Reports/Build.cs:12");
    expect(box).toHaveTextContent("probable");
    expect(screen.getByText("1 fail the CI")).toBeInTheDocument();
  });

  it("lists only the first possible violations and counts the rest", async () => {
    const many = Array.from({ length: 23 }, (_, index) => ({
      rule: "forbid:Shop.Reports>Shop.Checkout",
      kind: "forbid",
      from: `Reports.job_${index}`,
      to: "Audit.write_audit",
      places: [{ path: "Reports/Job.cs", line: 3, column: 1 }],
    }));
    fetchMock.mockImplementation((path: string) =>
      Promise.resolve(
        path.endsWith("rules.possible")
          ? answer({ scanned: true, violations: many })
          : answer(ANSWER),
      ),
    );
    render(() => <RulesScreen />);
    const box = await screen.findByRole("region", { name: "Possible violations" });
    expect(box).toHaveTextContent("Reports.job_19");
    expect(box).not.toHaveTextContent("Reports.job_20");
    expect(box).toHaveTextContent("… and 3 more. The console lists all of them.");
  });

  it("shows no box for possible violations when there are none", async () => {
    serve();
    render(() => <RulesScreen />);
    await screen.findByText("Shop.Reports.Job1.Run");
    expect(screen.queryByRole("region", { name: "Possible violations" })).not.toBeInTheDocument();
  });

  it("puts the card on how sure the result is below the rules", async () => {
    fetchMock.mockImplementation((path: string) =>
      Promise.resolve(
        path.endsWith("stats.overview")
          ? answer({ snapshot: 3, references: { certain: 30, probable: 10 } })
          : answer(ANSWER),
      ),
    );
    render(() => <RulesScreen />);
    const rule = await screen.findByText("Only through the public interface");
    const card = await screen.findByRole("region", { name: "How sure is this result?" });
    expect(rule.compareDocumentPosition(card) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("opens an explanation with all places under a violation and closes it again", async () => {
    serve();
    render(() => <RulesScreen />);
    await screen.findByText("Shop.Reports.Job1.Run");
    const toggle = screen.getAllByRole("button", { name: "Explain this violation" })[0]!;
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByText("Why is this a violation?")).not.toBeInTheDocument();
    fireEvent.click(toggle);
    expect(screen.getByText("Why is this a violation?")).toBeInTheDocument();
    expect(screen.getByText("Reports/Job1.cs:40:9")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Hide the explanation" }));
    expect(screen.queryByText("Why is this a violation?")).not.toBeInTheDocument();
  });

  it("opens the referring symbol in the explorer and switches off a name the scan does not know", async () => {
    serve();
    render(() => <RulesScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Shop.Reports.Job1.Run" }));
    expect(pendingFocus()).toEqual({ type: 101, member: null, kind: null, line: 18 });
    const gone = screen.getAllByRole("button", { name: "Shop.Checkout.Cart.Total" })[0];
    expect(gone).toBeDisabled();
    expect(gone).toHaveAttribute("title", expect.stringContaining("Scan again"));
  });

  it("shows every module of a ring as a link to the explorer, off without a symbol of the scan", async () => {
    const ring = (symbol: { id: number; kind: string } | null) =>
      serve({ rules: [cycleRule(symbol)] });
    ring({ id: 7, kind: "namespace" });
    const first = render(() => <RulesScreen />);
    const on = (await screen.findAllByRole("button", { name: "Shop.Data" }))[0] as HTMLElement;
    expect(on).toBeEnabled();
    expect(screen.getByRole("button", { name: "Shop.Api" })).toBeEnabled();
    fireEvent.click(on);
    expect(pendingFocus()).toEqual({ namespace: "Shop.Data" });
    first.unmount();
    ring(null);
    render(() => <RulesScreen />);
    const off = (await screen.findAllByRole("button", { name: "Shop.Data" }))[0] as HTMLElement;
    expect(off).toBeDisabled();
    expect(off).toHaveAttribute("title", expect.stringContaining("Scan again"));
  });

  it("shows the layer rule first, says what each layer may use and gives it no new-kind badge", async () => {
    serve();
    render(() => <RulesScreen />);
    expect(await screen.findByText("Api → Domain; Data → nothing")).toBeInTheDocument();
    expect(screen.getByText("Api → Domain; Data → nothing")).toBeInTheDocument();
    expect(screen.getAllByText("new rule kind")).toHaveLength(3);
  });

  it("explains a layer violation with the layers of both ends", async () => {
    const [layers, ...others] = ANSWER.rules;
    const broken = { ...violation(9, false), from_layer: "Data", to_layer: "Api" };
    serve({ rules: [{ ...layers!, new: 1, violations: [broken] }, ...others] });
    render(() => <RulesScreen />);
    await screen.findByText("Shop.Reports.Job9.Run");
    fireEvent.click(screen.getAllByRole("button", { name: "Explain this violation" })[0]!);
    expect(
      screen.getByText(
        "The layer Data may use nothing. Shop.Checkout.Cart.Total sits in the layer Api.",
      ),
    ).toBeInTheDocument();
  });

  it("holds the state with the button, shows what was written and reads the rules again", async () => {
    let held = false;
    fetchMock.mockImplementation((path: string) => {
      if (path.endsWith("rules.hold")) {
        held = true;
        return Promise.resolve(answer({ held_on: "2026-11-26", entries: 5 }));
      }
      return Promise.resolve(answer(held ? { ...ANSWER, new: 0, old: 5 } : ANSWER));
    });
    render(() => <RulesScreen />);
    expect(await screen.findByText("1 fail the CI")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Update baseline" }));
    expect(
      await screen.findByText(/Baseline updated on 2026-11-26: 5 violations/),
    ).toBeInTheDocument();
    expect(await screen.findByText("0 fail the CI")).toBeInTheDocument();
  });

  it("switches the button off for a Git project and for a project without a scan", async () => {
    serve({ holdable: false });
    const first = render(() => <RulesScreen />);
    await screen.findByText("Api → Domain; Data → nothing");
    const button = screen.getByRole("button", { name: "Update baseline" });
    expect(button).toBeDisabled();
    expect(button.getAttribute("title")).toMatch(/Folder projects only/);
    first.unmount();
    resetRules();
    serve({ scanned: false, rules: [] });
    render(() => <RulesScreen />);
    await screen.findByText(/has not been scanned yet/);
    expect(screen.getByRole("button", { name: "Update baseline" })).toBeDisabled();
  });

  it("opens the entries of the baseline with the tab of the rules", async () => {
    fetchMock.mockImplementation((path: string) =>
      Promise.resolve(
        path.endsWith("rules.baseline_entries")
          ? answer({ held_on: "2026-12-01", entries: [], total: 0 })
          : answer(ANSWER),
      ),
    );
    render(() => <RulesScreen />);
    await screen.findByText("Api → Domain; Data → nothing");
    fireEvent.click(screen.getByRole("button", { name: "View entries" }));
    expect(
      await screen.findByRole("heading", { name: "View and edit the baseline" }),
    ).toBeVisible();
    expect(screen.getByRole("tab", { name: /Rules/ })).toHaveAttribute("aria-selected", "true");
  });

  it("switches the entries button off without a baseline", async () => {
    serve({ held_on: null, old: 0, resolved: 0 });
    render(() => <RulesScreen />);
    await screen.findByText("No baseline");
    const button = screen.getByRole("button", { name: "View entries" });
    expect(button).toBeDisabled();
    expect(button.getAttribute("title")).toMatch(/no entries yet/);
  });

  it("shows the failure of holding the state", async () => {
    fetchMock.mockImplementation((path: string) =>
      Promise.resolve(
        path.endsWith("rules.hold") ? answer({ code: "CFG-104" }, 500) : answer(ANSWER),
      ),
    );
    render(() => <RulesScreen />);
    await screen.findByText("Api → Domain; Data → nothing");
    fireEvent.click(screen.getByRole("button", { name: "Update baseline" }));
    expect(await screen.findByRole("alert")).toBeInTheDocument();
  });

  /** Clicks "Open .codeskimr.toml" while `project_file.open` answers with `reply`. */
  async function clickOpen(reply: Response): Promise<void> {
    fetchMock.mockImplementation((path: string) =>
      Promise.resolve(path.endsWith("project_file.open") ? reply : answer(ANSWER)),
    );
    render(() => <RulesScreen />);
    await screen.findByText("Api → Domain; Data → nothing");
    fireEvent.click(screen.getByRole("button", { name: "Open .codeskimr.toml" }));
  }

  it("opens the project file with the button and says when it was created", async () => {
    await clickOpen(answer({ file: ".codeskimr.toml", created: true }));
    expect(await screen.findByText(/did not exist and was created empty/)).toBeInTheDocument();
  });

  it("shows the failure of opening", async () => {
    await clickOpen(answer({ code: "APP-605" }, 500));
    expect(await screen.findByRole("alert")).toBeInTheDocument();
  });

  it("says why the buttons are off while the rules are still being read", () => {
    serve({});
    render(() => <RulesScreen />);
    for (const name of ["Add rule", "Open .codeskimr.toml", "Update baseline"]) {
      const button = screen.getByRole("button", { name });
      expect(button).toBeDisabled();
      expect(button.getAttribute("title")).toMatch(/still being read/);
    }
  });

  it("says that it is still loading when the rules take long", async () => {
    vi.useFakeTimers();
    try {
      fetchMock.mockImplementation(() => new Promise<Response>(() => undefined));
      render(() => <RulesScreen />);
      expect(screen.queryByText(/Still loading/)).not.toBeInTheDocument();
      await vi.advanceTimersByTimeAsync(SLOW_LOAD_DELAY_MS + 1);
      expect(screen.getByText(/Still loading/)).toBeInTheDocument();
    } finally {
      vi.useRealTimers();
    }
  });

  it("says that reading failed instead of that it is still going on", async () => {
    fetchMock.mockImplementation(() => Promise.resolve(answer({ code: "CFG-102" }, 500)));
    render(() => <RulesScreen />);
    await screen.findByRole("alert");
    const button = screen.getByRole("button", { name: "Add rule" });
    expect(button).toBeDisabled();
    expect(button.getAttribute("title")).toMatch(/could not be read/);
  });

  it("gives the hold button the reason of a project without a scan", async () => {
    serve({ scanned: false, rules: [] });
    render(() => <RulesScreen />);
    await screen.findByText(/has not been scanned yet/);
    expect(screen.getByRole("button", { name: "Update baseline" }).getAttribute("title")).toMatch(
      /not been scanned/,
    );
  });

  it("switches the open button off for a Git project", async () => {
    serve({ holdable: false });
    render(() => <RulesScreen />);
    await screen.findByText("Api → Domain; Data → nothing");
    expect(screen.getByRole("button", { name: "Open .codeskimr.toml" })).toBeDisabled();
  });

  it("folds the rest of the violations away and shows them on request", async () => {
    serve();
    render(() => <RulesScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "… 1 more · Show all" }));
    expect(screen.getByText("Shop.Reports.Job4.Run")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Show fewer" }));
    expect(screen.queryByText("Shop.Reports.Job4.Run")).not.toBeInTheDocument();
  });

  it("says so when no state was held and when nothing was scanned or written", async () => {
    serve({ held_on: null, old: 0, resolved: 0 });
    render(() => <RulesScreen />);
    expect(await screen.findByText("No baseline")).toBeInTheDocument();
  });

  it("explains an unscanned project and a project file without rules", async () => {
    serve({ scanned: false, rules: [] });
    const first = render(() => <RulesScreen />);
    expect(await screen.findByText(/has not been scanned yet/)).toBeInTheDocument();
    first.unmount();
    resetRules();
    serve({ rules: [], holdable: false });
    render(() => <RulesScreen />);
    expect(await screen.findByText(/has no rules yet/)).toBeInTheDocument();
  });

  it("shows a ring of modules with its way round, its weakest edge and where to cut", async () => {
    serve({
      cycles: true,
      new: 1,
      rules: [cycleRule({ id: 7, kind: "namespace" })],
    });
    render(() => <RulesScreen />);
    expect(await screen.findByText("No cycles between modules")).toBeInTheDocument();
    expect(screen.getAllByRole("button", { name: "Shop.Data" })).toHaveLength(2);
    expect(screen.getByRole("button", { name: "Shop.Api" })).toBeInTheDocument();
    expect(screen.getByText("Resolvable over 1 edge with 1 place")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Show in the graph" }));
    expect(graphLevel()).toBe("modules");
    expect(wantedLayer()).toBe("Shop.Data");
  });

  it("reads in German too", async () => {
    setLanguage("de");
    serve();
    render(() => <RulesScreen />);
    expect(
      await screen.findByText("Verbot: Shop.Reports darf Shop.Checkout nicht nutzen"),
    ).toBeInTheDocument();
    expect(screen.getByText("3 bekannt")).toBeInTheDocument();
  });

  it("reads again by itself after a scan and keeps the rules when that read fails", async () => {
    resetDataVersions();
    serve();
    render(() => <RulesScreen />);
    await screen.findByText("Ban: Shop.Reports must not use Shop.Checkout");
    const reads = fetchMock.mock.calls.length;
    fetchMock.mockImplementation(() => Promise.reject(new Error("offline")));
    notifyDataChanged(1);
    await waitFor(() => expect(fetchMock.mock.calls.length).toBeGreaterThan(reads), {
      timeout: MERGE_MS * 5,
    });
    expect(screen.getByText("Ban: Shop.Reports must not use Shop.Checkout")).toBeInTheDocument();
  });
});
