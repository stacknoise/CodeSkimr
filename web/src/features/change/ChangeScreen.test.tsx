import { moment } from "../scan/moment";
import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { useClipboard } from "../../tests/clipboard";
import { setLanguage } from "../../shared/i18n/i18n";
import { pendingFocus } from "../../shared/navigation/navigation";
import { notifyDataChanged, resetDataVersions } from "../../shared/live/dataVersion";
import { MERGE_MS } from "../../shared/live/consts";
import {
  compareScans,
  compareWithCurrent,
  reloadForFilter,
  resetChange,
  showChangeTab,
} from "./change";
import { patchFilter } from "./filter";
import { ChangeScreen } from "./ChangeScreen";
import { TAB } from "./consts";
import type { ChangeAnswer, MetricsAnswer, SymbolOut, UsageOut } from "./types";

/** Opens the screen on a view the way an address with `?tab=` does (ADR 0157). */
function openOnTab(tab: string): void {
  window.history.replaceState(null, "", `/change?tab=${tab}`);
}

useServerSession();

function symbol(id: number, name: string, signature: string, visibility = "public"): SymbolOut {
  return {
    id,
    kind: "method",
    qualified_name: name,
    signature,
    visibility,
    path: `src/${name}.cs`,
  };
}

function usage(
  path: string,
  line: number,
  status: string,
  confidence = "certain",
  verified = false,
): UsageOut {
  return {
    from: { id: line, kind: "method", qualified_name: `Shop.Checkout.Flow${line}` },
    path,
    line,
    column: 5,
    kind: "call",
    confidence,
    verified,
    status,
  };
}

const SCANS = {
  schema: 1,
  keep: 5,
  average_ms: 2000,
  scans: [
    {
      snapshot: 9,
      scan: 9,
      created: 1_800_000_000,
      commit: "a41c9e2ffff",
      mode: "full",
      files: 3,
      symbols: 9,
      duration_ms: 2400,
      files_changed: 2,
    },
    {
      snapshot: 8,
      scan: 8,
      created: 1_799_990_000,
      commit: null,
      mode: "incremental",
      files: 3,
      symbols: 9,
      duration_ms: 600,
      files_changed: 1,
    },
    {
      snapshot: 7,
      scan: 7,
      created: 1_799_900_000,
      commit: null,
      mode: "full",
      files: 2,
      symbols: 7,
      duration_ms: null,
      files_changed: null,
    },
  ],
};

/** What `snapshots.list` answers: one entry per snapshot, each named by the scan that wrote it. */
const SNAPSHOTS = {
  schema: 1,
  snapshots: SCANS.scans.map((entry) => ({
    ...entry,
    program_version: null,
    confirmed: 0,
    last_confirmed: null,
    scans: [entry.scan],
    steps: [],
    languages: [],
  })),
};

const ROUND = symbol(1, "Price.Round", "decimal Round(decimal value)");
const ROUND_NEW = symbol(1, "Price.Round", "decimal Round(decimal value, RoundingMode mode)");
const LEGACY = symbol(2, "LegacyPricing.Calculate", "decimal Calculate()");

const ANSWER: ChangeAnswer = {
  schema: 1,
  project: 1,
  base: SCANS.scans[1] as ChangeAnswer["base"],
  target: SCANS.scans[0] as ChangeAnswer["target"],
  summary: {
    changed_symbols: 2,
    public_symbols: 2,
    usages_certain: 2,
    usages_probable: 1,
    usages_not_touched: 2,
    usages_not_touched_probable: 1,
  },
  added: {
    total: 1,
    is_cut: false,
    items: [symbol(5, "DiscountPolicy", "class DiscountPolicy", "internal")],
  },
  removed: { total: 1, is_cut: false, items: [LEGACY] },
  changed: {
    total: 1,
    is_cut: false,
    items: [{ base: ROUND, target: ROUND_NEW, reasons: ["signature"], narrowed: false }],
  },
  moved: {
    total: 1,
    is_cut: false,
    items: [
      {
        base: { ...symbol(6, "Money.Format", "string Format()"), path: "utils/money.ts" },
        target: { ...symbol(6, "Money.Format", "string Format()"), path: "shared/money.ts" },
        reasons: [],
        narrowed: false,
      },
    ],
  },
  critical: [{ annotation: 3, kind: "method", qualified_name: "Price.Round", outcome: "changed" }],
  layers: { new_violations: [{ from: "Api", to: "Data", count: 2 }], new_cycles: [] },
  impact: {
    total: 2,
    is_cut: false,
    items: [
      {
        symbol: ROUND,
        cause: "changed",
        reasons: ["signature"],
        narrowed: false,
        not_touched: 2,
        not_touched_probable: 1,
        usages: {
          total: 3,
          is_cut: false,
          items: [
            usage("Checkout/Flow.cs", 118, "not_touched", "certain", true),
            usage("Checkout/Flow.cs", 164, "not_touched", "probable"),
            usage("Orders/Service.cs", 88, "adapted"),
          ],
        },
      },
      {
        symbol: LEGACY,
        cause: "removed",
        reasons: [],
        narrowed: false,
        not_touched: 0,
        usages: { total: 1, is_cut: false, items: [usage("Reports/Month.cs", 57, "adapted")] },
      },
    ],
  },
  is_cut: false,
  direct_usages_only: true,
};

function serveChange(extra: Record<string, () => Response> = {}) {
  serve({
    "snapshots.list": () => answer(SNAPSHOTS),
    "scans.impact": () => answer(ANSWER),
    ...extra,
  });
}

function bodiesOf(command: string): unknown[] {
  return fetchMock.mock.calls
    .filter(([path]) => String(path).endsWith(command))
    .map(([, init]) => JSON.parse(String((init as RequestInit).body)));
}

beforeEach(() => {
  resetChange();
  showChangeTab(TAB.impact);
  openProject(1);
});

describe("ChangeScreen, view Impact", () => {
  it("shows the figures, the symbols with their state, the notes and the checklist of the first symbol", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    expect(await screen.findByText("changed symbols")).toBeInTheDocument();
    expect(screen.getByText("+1 ~1 −1")).toBeInTheDocument();
    const table = within(screen.getByRole("grid", { name: "Symbols the change touches" }));
    expect(table.getByText("Calculate")).toBeInTheDocument();
    expect(table.getByText("adapted")).toBeInTheDocument();
    expect(table.getByText("1 sure, 1 probable open")).toBeInTheDocument();
    expect(table.getAllByText("no checklist").length).toBeGreaterThan(0);
    expect(screen.getByText("1 new layer violation")).toBeInTheDocument();
    expect(screen.getByText("Api uses Data (2 references)")).toBeInTheDocument();
    expect(screen.getByText(/is marked as system critical and was changed\./)).toBeInTheDocument();
    expect(screen.getAllByTitle("Show Price.Round in the explorer").length).toBeGreaterThan(1);
    const panel = within(screen.getByRole("region", { name: "Usages of the selected symbol" }));
    expect(panel.getByText("Changed signature")).toBeInTheDocument();
    expect(panel.getByText(/Only direct usages are known/)).toBeInTheDocument();
  });

  it("narrows the usages to the verified or the presumed ones and starts again at all for another symbol (ADR 0171)", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const grid = await screen.findByRole("grid", { name: "Symbols the change touches" });
    const panel = () =>
      within(screen.getByRole("region", { name: "Usages of the selected symbol" }));
    expect(
      await screen.findByText("Preliminary: 2 of 3 places are not verified"),
    ).toBeInTheDocument();
    fireEvent.click(panel().getByRole("button", { name: "Verified only 1" }));
    expect(panel().getByText("118")).toBeInTheDocument();
    expect(panel().queryByText("164")).toBeNull();
    fireEvent.click(panel().getByRole("button", { name: "Presumed only 2" }));
    expect(panel().queryByText("118")).toBeNull();
    fireEvent.click(panel().getByRole("button", { name: "All 3" }));
    fireEvent.click(panel().getByRole("button", { name: "Verified only 1" }));
    grid.focus();
    fireEvent.keyDown(grid, { key: "ArrowUp" });
    const certainty = within(panel().getByRole("group", { name: "Certainty" }));
    expect(certainty.getByRole("button", { name: /^All/ })).toHaveAttribute("aria-pressed", "true");
  });

  it("selects a row with the arrow keys and lists only the open places until 'All' is pressed", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const grid = await screen.findByRole("grid", { name: "Symbols the change touches" });
    grid.focus();
    fireEvent.keyDown(grid, { key: "ArrowUp" });
    expect(
      within(screen.getByRole("region", { name: "Usages of the selected symbol" })).getByText(
        "Removed symbol",
      ),
    ).toBeInTheDocument();
    fireEvent.keyDown(grid, { key: "ArrowDown" });
    const panel = within(screen.getByRole("region", { name: "Usages of the selected symbol" }));
    expect(panel.getByText("Changed signature")).toBeInTheDocument();
    expect(panel.getByText("decimal Round(decimal value)")).toBeInTheDocument();
    expect(panel.getByText("decimal Round(decimal value, RoundingMode mode)")).toBeInTheDocument();
    expect(panel.queryByText("Flow88")).not.toBeInTheDocument();
    expect(panel.getAllByText("not touched")).toHaveLength(2);
    fireEvent.click(panel.getByRole("button", { name: "All · 3" }));
    expect(panel.getByText("Flow88")).toBeInTheDocument();
    expect(panel.getByText("adapted in the change")).toBeInTheDocument();
  });

  it("says under the usages that their lines belong to the older snapshot", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const panel = within(
      await screen.findByRole("region", { name: "Usages of the selected symbol" }),
    );
    expect(
      panel.getByText(/^The lines of the usages belong to the older snapshot of .+\./),
    ).toBeInTheDocument();
  });

  it("greys out the filter in between for one target and says why (ADR 0278)", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const toggle = await screen.findByRole("button", { name: "Only in between" });
    expect(toggle).toBeDisabled();
    expect(toggle).toHaveAttribute("title", expect.stringContaining("several target snapshots"));
  });

  it("asks the server for the symbols in between when the filter is pressed with several targets", async () => {
    serveChange();
    compareScans(1, 7, 9, [8]);
    render(() => <ChangeScreen />);
    const toggle = await screen.findByRole("button", { name: "Only in between" });
    await waitFor(() => expect(toggle).toBeEnabled());
    fireEvent.click(toggle);
    await waitFor(() =>
      expect(bodiesOf("scans.impact").at(-1)).toMatchObject({
        only_in_between: true,
        more_targets: [8],
      }),
    );
  });

  it("keeps the view usable and asks with the further targets when the target is made of several snapshots (ADR 0278)", async () => {
    serveChange();
    compareScans(1, 7, 9, [8]);
    render(() => <ChangeScreen />);
    await waitFor(() =>
      expect(bodiesOf("scans.impact").at(-1)).toMatchObject({ more_targets: [8] }),
    );
    expect(screen.getByRole("tab", { name: "Impact" })).toBeEnabled();
    expect(screen.getByRole("tab", { name: "Metrics" })).toBeEnabled();
  });

  it("shows all chosen snapshots as a timeline when the target is made of several (ADR 0278)", async () => {
    serveChange();
    compareScans(1, 7, 9, [8]);
    render(() => <ChangeScreen />);
    const line = await screen.findByRole("list", { name: "Chosen snapshots in order of time" });
    const points = within(line).getAllByRole("listitem");
    expect(points).toHaveLength(3);
    expect(points[0]).toHaveTextContent("Base (before)");
    expect(points[0]).toHaveTextContent(moment(1_799_900_000));
    expect(points[1]).toHaveTextContent(moment(1_799_990_000));
    expect(points[2]).toHaveTextContent(moment(1_800_000_000));
    expect(points[1]).toHaveTextContent("in between");
    expect(points[2]).toHaveTextContent("Target (after)");
    expect(screen.getByText("3 snapshots compared")).toBeInTheDocument();
    expect(screen.queryByLabelText("Base (before)")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Change selection" })).toBeInTheDocument();
  });

  it("falls back to the two selectors when a chosen snapshot is gone from the list", async () => {
    serveChange();
    compareScans(1, 7, 9, [99]);
    render(() => <ChangeScreen />);
    expect(await screen.findByLabelText("Base (before)")).toBeInTheDocument();
    expect(screen.queryByRole("list", { name: "Chosen snapshots in order of time" })).toBeNull();
  });

  it("keeps the list to one snapshot when its point is pressed, and back when pressed again", async () => {
    serveChange();
    compareScans(1, 7, 9, [8]);
    render(() => <ChangeScreen />);
    const line = await screen.findByRole("list", { name: "Chosen snapshots in order of time" });
    const [middle] = within(line).getAllByRole("button");
    expect(within(line).getAllByRole("button")).toHaveLength(2);
    fireEvent.click(middle as HTMLElement);
    await waitFor(() =>
      expect(bodiesOf("scans.impact").at(-1)).toMatchObject({ only_from: 8, more_targets: [8] }),
    );
    await waitFor(() =>
      expect(within(line).getAllByRole("button")[0]).toHaveAttribute("aria-pressed", "true"),
    );
    fireEvent.click(within(line).getAllByRole("button")[0] as HTMLElement);
    await waitFor(() => expect(bodiesOf("scans.impact").at(-1)).not.toHaveProperty("only_from"));
  });

  it("shows the column State from in the comparison only for several targets", async () => {
    serveChange();
    showChangeTab(TAB.compare);
    compareScans(1, 7, 9, [8]);
    const many = render(() => <ChangeScreen />);
    expect(await screen.findByRole("columnheader", { name: /State from/ })).toBeInTheDocument();
    many.unmount();
    resetChange();
    showChangeTab(TAB.compare);
    compareScans(1, 7, 9);
    render(() => <ChangeScreen />);
    expect((await screen.findAllByRole("columnheader", { name: /Change/ })).length).toBeGreaterThan(
      0,
    );
    expect(screen.queryByRole("columnheader", { name: /State from/ })).not.toBeInTheDocument();
  });

  it("groups the selectors into releases and snapshots and shows a release as a diamond (ADR 0290)", async () => {
    const oldest = SNAPSHOTS.snapshots[2] as (typeof SNAPSHOTS.snapshots)[number];
    serveChange({
      "releases.list": () =>
        answer({
          schema: 1,
          releases: [
            {
              snapshot: oldest.snapshot,
              name: "v0.9.0",
              note: null,
              created: oldest.created,
              commit: null,
              mode: "full",
              files: 1,
              symbols: 1,
            },
          ],
        }),
    });
    const two = render(() => <ChangeScreen />);
    const base = await screen.findByLabelText("Base (before)");
    const groups = within(base).getAllByRole("group");
    expect(groups.map((group) => group.getAttribute("label"))).toEqual(["Releases", "Snapshots"]);
    expect(within(groups[0] as HTMLElement).getByText(/v0\.9\.0/)).toBeInTheDocument();
    two.unmount();
    resetChange();
    compareScans(1, 7, 9, [8]);
    render(() => <ChangeScreen />);
    const line = await screen.findByRole("list", { name: "Chosen snapshots in order of time" });
    expect(within(line).getAllByRole("listitem")[0]).toHaveTextContent(/v0\.9\.0/);
  });

  it("shows no group in the selectors of a project without a release", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const base = await screen.findByLabelText("Base (before)");
    expect(within(base).queryAllByRole("group")).toHaveLength(0);
  });

  it("keeps the two selectors for two snapshots", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    expect(await screen.findByLabelText("Base (before)")).toBeInTheDocument();
    expect(screen.queryByRole("list", { name: "Chosen snapshots in order of time" })).toBeNull();
  });

  it("moves between the views with the arrow keys of the tab list", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const impact = await screen.findByRole("tab", { name: "Impact" });
    impact.focus();
    fireEvent.keyDown(impact, { key: "ArrowRight" });
    expect(screen.getByRole("tab", { name: "Comparison", selected: true })).toBeInTheDocument();
    expect(
      await screen.findByText(
        'Two snapshots of the same project. "Impact" shows the places that are hit.',
      ),
    ).toBeInTheDocument();
  });
});

const SEARCH = "Search by path";
const REGION = { name: "Usages of the selected symbol" };

/** Renders a comparison with one symbol whose content alone changed (with `usages` its number of
 * direct usages) and returns its table. */
async function renderContentOnly(usages?: number) {
  const body = symbol(8, "Price.Total", "int Total()");
  const none = { total: 0, is_cut: false, items: [] };
  const matched = { base: body, target: body, reasons: ["content"], narrowed: false, usages };
  serveChange({
    "scans.impact": () =>
      answer({
        ...ANSWER,
        changed: { total: 1, is_cut: false, items: [matched] },
        removed: none,
        added: none,
        moved: none,
        impact: none,
      }),
  });
  render(() => <ChangeScreen />);
  return within(await screen.findByRole("grid", { name: "Symbols the change touches" }));
}

describe("ChangeScreen, open places counted apart (issue #978)", () => {
  it("names the sure and the probable open places apart in the figure and the table", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const table = within(await screen.findByRole("grid", { name: "Symbols the change touches" }));
    expect(table.getByText("1 sure, 1 probable open")).toBeInTheDocument();
    const figure = screen.getByText("places not adapted").parentElement as HTMLElement;
    expect(within(figure).getByText("1")).toBeInTheDocument();
    expect(within(figure).getByText("+ 1 probable")).toBeInTheDocument();
  });

  it("takes the numbers from the server, so a cut list never shows 'adapted' for open places", async () => {
    const cut = {
      symbol: ROUND,
      cause: "changed",
      reasons: ["signature"],
      narrowed: false,
      not_touched: 7,
      not_touched_probable: 2,
      usages: {
        total: 40,
        is_cut: true,
        items: [usage("Checkout/Flow.cs", 118, "adapted")],
      },
    };
    serveChange({
      "scans.impact": () =>
        answer({
          ...ANSWER,
          summary: { ...ANSWER.summary, usages_not_touched: 7, usages_not_touched_probable: 2 },
          impact: { total: 1, is_cut: true, items: [cut] },
        }),
    });
    render(() => <ChangeScreen />);
    const table = within(await screen.findByRole("grid", { name: "Symbols the change touches" }));
    const pill = table.getByText("5 sure, 2 probable open");
    expect(pill).toHaveAttribute("title", expect.stringContaining("cut"));
    expect(table.queryByText("adapted")).not.toBeInTheDocument();
    const figure = screen.getByText("places not adapted").parentElement as HTMLElement;
    expect(within(figure).getByText("5")).toBeInTheDocument();
    expect(within(figure).getByText("+ 2 probable")).toBeInTheDocument();
  });

  it("calls a symbol whose open places are all probable 'probable open', not open for sure", async () => {
    const probableOnly = {
      symbol: ROUND,
      cause: "changed",
      reasons: ["signature"],
      narrowed: false,
      not_touched: 1,
      not_touched_probable: 1,
      usages: {
        total: 1,
        is_cut: false,
        items: [usage("Checkout/Flow.cs", 118, "not_touched", "probable")],
      },
    };
    serveChange({
      "scans.impact": () =>
        answer({
          ...ANSWER,
          summary: { ...ANSWER.summary, usages_not_touched: 1, usages_not_touched_probable: 1 },
          impact: { total: 1, is_cut: false, items: [probableOnly] },
        }),
    });
    render(() => <ChangeScreen />);
    const table = within(await screen.findByRole("grid", { name: "Symbols the change touches" }));
    expect(table.getByText("1 probable open")).toBeInTheDocument();
    const figure = screen.getByText("places not adapted").parentElement as HTMLElement;
    expect(within(figure).getByText("0")).toBeInTheDocument();
  });
});

describe("ChangeScreen, places over a bridge rule", () => {
  const bridged = {
    symbol: ROUND,
    cause: "changed",
    reasons: ["signature"],
    narrowed: false,
    not_touched: 0,
    not_touched_probable: 0,
    not_touched_bridged: 1,
    usages: { total: 0, is_cut: false, items: [] },
    bridged: {
      total: 2,
      is_cut: false,
      items: [
        {
          from: { id: 90, kind: "function", qualified_name: "web.api.loadOrders" },
          path: "web/api.ts",
          rule: "orders",
          kind: "route",
          contract: "GET /api/orders",
          status: "not_touched",
        },
        {
          from: { id: 91, kind: "function", qualified_name: "web.api.saveOrder" },
          path: "web/api.ts",
          rule: "orders",
          kind: "route",
          contract: "POST /api/orders",
          status: "adapted",
        },
      ],
    },
  };

  function serveBridged() {
    serveChange({
      "scans.impact": () =>
        answer({
          ...ANSWER,
          summary: {
            ...ANSWER.summary,
            usages_not_touched: 0,
            usages_not_touched_probable: 0,
            usages_bridged: 2,
            usages_not_touched_bridged: 1,
          },
          impact: { total: 1, is_cut: false, items: [bridged] },
        }),
    });
  }

  it("names the open places over a bridge apart in the figure and the table", async () => {
    serveBridged();
    render(() => <ChangeScreen />);
    const table = within(await screen.findByRole("grid", { name: "Symbols the change touches" }));
    expect(table.getByText("1 open via bridge")).toBeInTheDocument();
    const figure = screen.getByText("places not adapted").parentElement as HTMLElement;
    expect(within(figure).getByText("0")).toBeInTheDocument();
    expect(within(figure).getByText("+ 1 via bridge")).toBeInTheDocument();
  });

  it("lists the bridge uses in the panel, marked as via bridge, and leaves out the adapted ones in 'only open'", async () => {
    serveBridged();
    render(() => <ChangeScreen />);
    await screen.findByRole("grid", { name: "Symbols the change touches" });
    expect(await screen.findByText("Via bridge: 2")).toBeInTheDocument();
    expect(screen.getByText("loadOrders")).toBeInTheDocument();
    expect(screen.getByText("saveOrder")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /^Only open/ }));
    expect(screen.queryByText("saveOrder")).not.toBeInTheDocument();
    expect(screen.getByText("loadOrders")).toBeInTheDocument();
  });
});

describe("ChangeScreen, explanations of a row", () => {
  const CONTENT_HINT = /Only a hash of the content is stored/;

  it("explains the chip, the missing checklist and the missing number by tooltips", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const table = within(await screen.findByRole("grid", { name: "Symbols the change touches" }));
    expect(table.getByText("Signature")).toHaveAttribute(
      "title",
      expect.stringContaining("callers can break"),
    );
    expect(table.getByText("new")).toHaveAttribute(
      "title",
      expect.stringContaining("only in the newer snapshot"),
    );
    const none = table.getAllByText("no checklist")[0];
    expect(none).toHaveAttribute("title", expect.stringContaining("cannot break"));
  });

  it("explains a change of the content alone and says why there is no old code", async () => {
    const table = await renderContentOnly();
    expect(table.getByText("Content")).toHaveAttribute("title", expect.stringContaining("body"));
    expect(table.getByText("no checklist")).toBeInTheDocument();
    expect(screen.getByText(CONTENT_HINT)).toBeInTheDocument();
  });

  it("shows no such hint for a change of the signature", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    await screen.findByRole("grid", { name: "Symbols the change touches" });
    expect(screen.queryByText(CONTENT_HINT)).not.toBeInTheDocument();
  });
});

describe("ChangeScreen, filter of the symbols", () => {
  it("searches by qualified name, counts the rows and moves the selection off a hidden row", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const search = await screen.findByRole("searchbox", { name: SEARCH });
    expect(screen.getByText("4 of 4")).toBeInTheDocument();
    expect(within(screen.getByRole("region", REGION)).getByText("Changed signature")).toBeVisible();
    fireEvent.input(search, { target: { value: "legacy" } });
    expect(screen.getByText("1 of 4")).toBeInTheDocument();
    const table = within(screen.getByRole("grid", { name: "Symbols the change touches" }));
    expect(table.queryByText("Round")).not.toBeInTheDocument();
    expect(within(screen.getByRole("region", REGION)).getByText("Removed symbol")).toBeVisible();
  });

  it("keeps only the public symbols, the kinds of change, the kinds of symbol and the open ones", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    await screen.findByRole("searchbox", { name: SEARCH });
    const table = () => within(screen.getByRole("grid", { name: "Symbols the change touches" }));
    fireEvent.click(screen.getByRole("button", { name: "Only public" }));
    expect(screen.getByText("3 of 4")).toBeInTheDocument();
    expect(table().queryByText("DiscountPolicy")).not.toBeInTheDocument();
    fireEvent.change(screen.getByRole("combobox", { name: "Kind of change" }), {
      target: { value: "moved" },
    });
    expect(screen.getByText("1 of 4")).toBeInTheDocument();
    expect(table().getByText("Format")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Reset filter" }));
    expect(screen.getByText("4 of 4")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Only with open places" }));
    expect(screen.getByText("1 of 4")).toBeInTheDocument();
    expect(table().getByText("1 sure, 1 probable open")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Reset filter" }));
    fireEvent.change(screen.getByRole("combobox", { name: "Kind of symbol" }), {
      target: { value: "class" },
    });
    expect(screen.getByText("No symbol matches the filter.")).toBeInTheDocument();
    expect(screen.queryByRole("region", REGION)).not.toBeInTheDocument();
  });

  it("says so when no symbol matches, and the reset button brings the list back", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const search = await screen.findByRole("searchbox", { name: SEARCH });
    fireEvent.input(search, { target: { value: "no such symbol" } });
    expect(screen.getByText("No symbol matches the filter.")).toBeInTheDocument();
    expect(screen.getByText("0 of 4")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Reset filter" }));
    expect(screen.getByRole("grid", { name: "Symbols the change touches" })).toBeInTheDocument();
  });

  it("asks the server for the filter after a pause, so a search also finds what a cut list left out", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const search = await screen.findByRole("searchbox", { name: SEARCH });
    expect(bodiesOf("scans.impact")).toEqual([{ project: 1 }]);
    fireEvent.input(search, { target: { value: "legacy" } });
    fireEvent.click(screen.getByRole("button", { name: "Only public" }));
    await waitFor(() => expect(bodiesOf("scans.impact")).toHaveLength(2));
    expect(bodiesOf("scans.impact")[1]).toMatchObject({
      project: 1,
      name: "legacy",
      public_only: true,
    });
  });

  it("asks the server for the sort of a head, so a sort reaches the symbols a cut list leaves out (ADR 0205)", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const grid = await screen.findByRole("grid", { name: "Symbols the change touches" });
    expect(bodiesOf("scans.impact")).toEqual([{ project: 1 }]);
    fireEvent.click(within(grid).getByRole("button", { name: "Path" }));
    await waitFor(() => expect(bodiesOf("scans.impact")).toHaveLength(2));
    expect(bodiesOf("scans.impact")[1]).toMatchObject({
      project: 1,
      sort: { column: "owner", descending: false },
    });
  });

  it("keeps the filter row and the kinds to choose from when the server finds nothing", async () => {
    const empty = { is_cut: false, total: 0, items: [] };
    serveChange({
      "scans.impact": () => {
        const asked = bodiesOf("scans.impact").at(-1) as { name?: string };
        return answer(
          asked.name === undefined
            ? ANSWER
            : {
                ...ANSWER,
                added: empty,
                removed: empty,
                changed: empty,
                moved: empty,
                impact: empty,
              },
        );
      },
    });
    render(() => <ChangeScreen />);
    const search = await screen.findByRole("searchbox", { name: SEARCH });
    fireEvent.input(search, { target: { value: "nothing like it" } });
    expect(await screen.findByText("No symbol matches the filter.")).toBeInTheDocument();
    expect(screen.getByRole("searchbox", { name: SEARCH })).toBeInTheDocument();
    expect(
      within(screen.getByRole("combobox", { name: "Kind of symbol" })).getByRole("option", {
        name: /method/,
      }),
    ).toBeInTheDocument();
  });

  it("is honest about a cut answer: it counts the listed rows and names the total", async () => {
    serveChange({
      "scans.impact": () =>
        answer({
          ...ANSWER,
          is_cut: true,
          changed: { ...ANSWER.changed, total: 2305, is_cut: true },
        }),
    });
    render(() => <ChangeScreen />);
    expect(await screen.findByText("4 of 4 listed (2,308 in all)")).toBeInTheDocument();
  });

  it("filters the list of the view Comparison too, with the filter for open places greyed out", async () => {
    openOnTab(TAB.compare);
    serveChange();
    render(() => <ChangeScreen />);
    const search = await screen.findByRole("searchbox", { name: SEARCH });
    const open = screen.getByRole("button", { name: "Only with open places" });
    expect(open).toBeDisabled();
    expect(open).toHaveAttribute("title", expect.stringContaining("no checklist"));
    fireEvent.input(search, { target: { value: "money" } });
    const list = within(screen.getByRole("table", { name: "The symbols of the difference" }));
    expect(list.getByText("Format")).toBeInTheDocument();
    expect(list.queryByText("Round")).not.toBeInTheDocument();
    expect(screen.getByText("1 of 4")).toBeInTheDocument();
  });

  it("shows the level of attention with its reasons, counts the levels and filters only high (ADR 0291)", async () => {
    openOnTab(TAB.compare);
    const risk = (id: number, cause: string, level: string, reason: string) => ({
      id,
      cause,
      level,
      usages_read: true,
      reasons: [{ reason, hard: level === "high", count: 2 }],
    });
    serveChange({
      "scans.impact": () =>
        answer({
          ...ANSWER,
          risk: [
            risk(ROUND_NEW.id, "changed", "high", "open_usages"),
            risk(5, "added", "routine", "untested"),
            risk(6, "moved", "routine", "hotspot"),
          ],
        }),
    });
    render(() => <ChangeScreen />);
    const list = within(
      await screen.findByRole("table", { name: "The symbols of the difference" }),
    );
    expect(list.getByText("2 usages not adapted")).toBeInTheDocument();
    expect(list.getAllByText("Routine").length).toBe(2);
    expect(screen.getByText("Medium")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Only high" }));
    expect(screen.getByText("1 of 4")).toBeInTheDocument();
    expect(list.queryByText("Hotspot")).not.toBeInTheDocument();
  });

  it("says that the reason new finding was not checked, and says nothing when it was", async () => {
    openOnTab(TAB.compare);
    const withRisk = (checked: boolean) =>
      answer({
        ...ANSWER,
        new_finding_checked: checked,
        risk: [
          {
            id: ROUND_NEW.id,
            cause: "changed",
            level: "routine",
            usages_read: true,
            reasons: [],
          },
        ],
      });
    const NOTE = /was not checked for this pair/;
    serveChange({ "scans.impact": () => withRisk(false) });
    const first = render(() => <ChangeScreen />);
    expect(await screen.findByText(NOTE)).toBeInTheDocument();
    first.unmount();
    serveChange({ "scans.impact": () => withRisk(true) });
    render(() => <ChangeScreen />);
    await screen.findByRole("table", { name: "The symbols of the difference" });
    expect(screen.queryByText(NOTE)).not.toBeInTheDocument();
  });
});

/** The names in the first column of the rows of a table, in the order shown. */
function symbolColumn(table: HTMLElement): string[] {
  return within(table)
    .getAllByRole("row")
    .slice(1)
    .map((row) => row.querySelectorAll("td")[1]?.textContent ?? "");
}

describe("ChangeScreen, order of the lists", () => {
  it("sorts the table of the impact by a column head, after the filter, and keeps the selection", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const grid = await screen.findByRole("grid", { name: "Symbols the change touches" });
    const selected = () => grid.querySelector("tr[aria-selected='true']")?.textContent ?? "";
    expect(selected()).toContain("Round");
    fireEvent.click(within(grid).getByRole("button", { name: "Symbol" }));
    expect(symbolColumn(grid).map((text) => text.replace(/^\W*\w\s?/, ""))).toEqual([
      expect.stringContaining("Calculate"),
      expect.stringContaining("DiscountPolicy"),
      expect.stringContaining("Format"),
      expect.stringContaining("Round"),
    ]);
    expect(within(grid).getByRole("columnheader", { name: /Symbol/ })).toHaveAttribute(
      "aria-sort",
      "ascending",
    );
    expect(selected()).toContain("Round");
    fireEvent.click(within(grid).getByRole("button", { name: "Symbol" }));
    expect(symbolColumn(grid)[0]).toContain("Round");
    fireEvent.click(within(grid).getByRole("button", { name: "Symbol" }));
    expect(symbolColumn(grid)[0]).toContain("Calculate");
    fireEvent.click(within(grid).getByRole("button", { name: "Symbol" }));
    fireEvent.input(screen.getByRole("searchbox", { name: SEARCH }), { target: { value: "o" } });
    expect(screen.getByText("3 of 4")).toBeInTheDocument();
  });

  it("sorts the list of the comparison by a column head and filters first", async () => {
    openOnTab(TAB.compare);
    serveChange();
    render(() => <ChangeScreen />);
    const list = await screen.findByRole("table", { name: "The symbols of the difference" });
    fireEvent.click(within(list).getByRole("button", { name: "File" }));
    const files = within(list)
      .getAllByRole("row")
      .slice(1)
      .map((row) => row.querySelectorAll("td")[3]?.textContent);
    expect(files).toEqual([...files].sort((a, b) => (a ?? "").localeCompare(b ?? "")));
    fireEvent.input(screen.getByRole("searchbox", { name: SEARCH }), {
      target: { value: "money" },
    });
    expect(within(list).getAllByRole("row")).toHaveLength(2);
  });
});

describe("ChangeScreen, button Copy as Markdown", () => {
  const setClipboard = useClipboard();
  const TEXT = { markdown: "<!-- codeskimr-change -->\n## Impact" };

  it("asks for the text of the two scans shown, in the language of the UI, and copies it", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    setClipboard({ writeText });
    setLanguage("de");
    serveChange({ "scans.impact_markdown": () => answer(TEXT) });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Als Markdown kopieren" }));
    expect(await screen.findByRole("button", { name: "Kopiert" })).toBeInTheDocument();
    expect(writeText).toHaveBeenCalledWith(TEXT.markdown);
    expect(bodiesOf("scans.impact_markdown")).toEqual([
      { project: 1, base: ANSWER.base.snapshot, target: ANSWER.target.snapshot, language: "de" },
    ]);
  });

  it("copies the metric changes of the level shown in the view Metrics", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    setClipboard({ writeText });
    const metrics = { markdown: "<!-- codeskimr-metrics -->\n## Metrics" };
    serveChange({
      "scans.metrics": () => answer(METRICS),
      "scans.metrics_markdown": () => answer(metrics),
    });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: "Metrics" }));
    await screen.findByText("Got worse", { selector: "h2" });
    fireEvent.click(screen.getByRole("button", { name: "Copy as Markdown" }));
    expect(await screen.findByRole("button", { name: "Copied" })).toBeInTheDocument();
    expect(writeText).toHaveBeenCalledWith(metrics.markdown);
    expect(bodiesOf("scans.metrics_markdown")).toEqual([
      {
        project: 1,
        base: ANSWER.base.snapshot,
        target: ANSWER.target.snapshot,
        level: "member",
        language: "en",
      },
    ]);
  });

  it("copies only the metric that is chosen, as the lists show it", async () => {
    setClipboard({ writeText: vi.fn().mockResolvedValue(undefined) });
    serveChange({
      "scans.metrics": () => answer(METRICS),
      "scans.metrics_markdown": () => answer({ markdown: "x" }),
    });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: "Metrics" }));
    fireEvent.click(await screen.findByRole("button", { name: "Maintainability" }));
    fireEvent.click(screen.getByRole("button", { name: "Copy as Markdown" }));
    await screen.findByRole("button", { name: "Copied" });
    expect(bodiesOf("scans.metrics_markdown").at(-1)).toMatchObject({ metrics: ["mi"] });
  });

  it("says so when the browser has no clipboard", async () => {
    setClipboard(undefined);
    serveChange({ "scans.impact_markdown": () => answer(TEXT) });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Copy as Markdown" }));
    expect(await screen.findByRole("button", { name: "Not copied" })).toBeInTheDocument();
  });

  it("says so when the command fails, and is not offered in the view Comparison", async () => {
    setClipboard({ writeText: vi.fn() });
    serveChange({ "scans.impact_markdown": () => answer({ code: "PRJ-201" }, 404) });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Copy as Markdown" }));
    expect(await screen.findByRole("button", { name: "Not copied" })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("tab", { name: "Comparison" }));
    expect(screen.queryByRole("button", { name: /Not copied|Copy as Markdown/ })).toBeNull();
  });
});

describe("ChangeScreen, moved and cut", () => {
  it("shows the usage count of a symbol whose content alone changed, with its explanation", async () => {
    const table = await renderContentOnly(7);
    expect(table.getByText("7")).toHaveAttribute(
      "title",
      expect.stringContaining("older snapshot"),
    );
  });

  it("lists a moved symbol that changed its signature with its checklist", async () => {
    const moved = {
      base: { ...symbol(6, "Money.Format", "string Format(int a)"), path: "utils/money.ts" },
      target: { ...symbol(6, "Money.Format", "string Format(long a)"), path: "shared/money.ts" },
      reasons: ["signature"],
      narrowed: false,
    };
    const impact = {
      symbol: moved.base,
      cause: "changed",
      reasons: ["signature"],
      narrowed: false,
      not_touched: 1,
      usages: { total: 1, is_cut: false, items: [usage("Web/Cart.cs", 17, "not_touched")] },
    };
    serveChange({
      "scans.impact": () =>
        answer({
          ...ANSWER,
          changed: { total: 0, is_cut: false, items: [] },
          removed: { total: 0, is_cut: false, items: [] },
          added: { total: 0, is_cut: false, items: [] },
          moved: { total: 1, is_cut: false, items: [moved] },
          impact: { total: 1, is_cut: false, items: [impact] },
        }),
    });
    render(() => <ChangeScreen />);
    const table = within(await screen.findByRole("grid", { name: "Symbols the change touches" }));
    expect(table.getByText("Format")).toBeInTheDocument();
    expect(table.getByText("moved")).toBeInTheDocument();
    expect(table.getByText("1 open")).toBeInTheDocument();
    expect(screen.getByText("Flow17")).toBeInTheDocument();
  });

  it("says that the counts of the reasons cover only the listed symbols when the list was cut", async () => {
    openOnTab(TAB.compare);
    serveChange({
      "scans.impact": () =>
        answer({ ...ANSWER, is_cut: true, changed: { ...ANSWER.changed, total: 9, is_cut: true } }),
    });
    render(() => <ChangeScreen />);
    expect(
      await screen.findByText("Of the 1 listed: Signature 1 · Visibility 0 · Content 0"),
    ).toBeInTheDocument();
    expect(screen.getByText("9")).toBeInTheDocument();
  });
});

describe("ChangeScreen, view Comparison", () => {
  it("shows the four counts, the list of the symbols and the selectors with the scans of the answer", async () => {
    openOnTab(TAB.compare);
    serveChange();
    render(() => <ChangeScreen />);
    expect(await screen.findByText("Signature 1 · Visibility 0 · Content 0")).toBeInTheDocument();
    const list = within(screen.getByRole("table", { name: "The symbols of the difference" }));
    expect(list.getByText("utils/money.ts → shared/money.ts")).toBeInTheDocument();
    expect(list.getByText("Round")).toBeInTheDocument();
    expect(list.getAllByText("removed")).toHaveLength(1);
    expect(screen.getByLabelText("Base (before)")).toHaveValue("8");
    expect(screen.getByLabelText("Target (after)")).toHaveValue("9");
  });

  it("offers only older scans as the base and compares the pick with the button", async () => {
    openOnTab(TAB.compare);
    serveChange();
    render(() => <ChangeScreen />);
    const base = await screen.findByLabelText("Base (before)");
    const run = screen.getByRole("button", { name: "Compare" });
    await vi.waitFor(() => expect(run).toBeEnabled());
    expect(within(base).getAllByRole("option")).toHaveLength(2);
    fireEvent.change(base, { target: { value: "7" } });
    fireEvent.click(run);
    await vi.waitFor(() => expect(bodiesOf("scans.impact")).toHaveLength(2));
    expect(bodiesOf("scans.impact")[1]).toEqual({ project: 1, base: 7, target: 9 });
  });

  it("starts with the scan the history asked for as the base and the newest scan as the target", async () => {
    serveChange();
    compareWithCurrent(1, 7);
    render(() => <ChangeScreen />);
    expect(
      await screen.findByRole("tab", { name: "Comparison", selected: true }),
    ).toBeInTheDocument();
    await vi.waitFor(() => expect(bodiesOf("scans.impact")).toHaveLength(1));
    expect(bodiesOf("scans.impact")[0]).toEqual({ project: 1, base: 7 });
  });
});

describe("ChangeScreen, scans without a change", () => {
  /** Snapshot 9 was written by scan 28 and confirmed by the scans 29 and 30; snapshot 8 is older. */
  const REPEATED = {
    ...SNAPSHOTS,
    snapshots: [
      { ...SNAPSHOTS.snapshots[0], scan: 28, scans: [30, 29, 28], confirmed: 2 },
      { ...SNAPSHOTS.snapshots[1], scan: 8, scans: [8] },
    ],
  };
  const SAME = {
    ...ANSWER,
    base: SCANS.scans[1] as ChangeAnswer["base"],
    target: { ...SCANS.scans[0], scan: 28 } as ChangeAnswer["target"],
    added: { total: 0, is_cut: false, items: [] },
    removed: { total: 0, is_cut: false, items: [] },
    changed: { total: 0, is_cut: false, items: [] },
    moved: { total: 0, is_cut: false, items: [] },
    impact: { total: 0, is_cut: false, items: [] },
    layers: { new_violations: [], new_cycles: [] },
    critical: [],
  };

  it("says that nothing changed when the answer names one snapshot at both ends", async () => {
    const one = { ...SAME, base: { ...SAME.target } };
    serveChange({ "snapshots.list": () => answer(REPEATED), "scans.impact": () => answer(one) });
    render(() => <ChangeScreen />);
    expect(
      await screen.findByText(/Nothing changed: both snapshots have the same content/),
    ).toBeInTheDocument();
    expect(bodiesOf("scans.impact")[0]).toEqual({ project: 1 });
  });

  it("offers every snapshot once and never the scans that only confirmed one", async () => {
    openOnTab(TAB.compare);
    serveChange({ "snapshots.list": () => answer(REPEATED), "scans.impact": () => answer(SAME) });
    render(() => <ChangeScreen />);
    const target = await screen.findByLabelText("Target (after)");
    await vi.waitFor(() => expect(target).toHaveValue("28"));
    expect(screen.getByLabelText("Base (before)")).toHaveValue("8");
    expect(within(target).getAllByRole("option")).toHaveLength(1);
    expect(within(screen.getByLabelText("Base (before)")).getAllByRole("option")).toHaveLength(1);
  });

  it("shows the newest snapshot as the target when the default compares one snapshot with itself", async () => {
    openOnTab(TAB.compare);
    const one = { ...SAME, base: { ...SAME.target } };
    serveChange({ "snapshots.list": () => answer(REPEATED), "scans.impact": () => answer(one) });
    render(() => <ChangeScreen />);
    const target = await screen.findByLabelText("Target (after)");
    await vi.waitFor(() => expect(target).toHaveValue("28"));
    await vi.waitFor(() => expect(screen.getByLabelText("Base (before)")).toHaveValue("28"));
    expect(within(target).getAllByRole("option")).toHaveLength(1);
  });

  it("names a snapshot by its id when the choice comes from a scan that confirmed it", async () => {
    openOnTab(TAB.compare);
    serveChange({ "snapshots.list": () => answer(REPEATED), "scans.impact": () => answer(SAME) });
    compareScans(1, 29, null);
    render(() => <ChangeScreen />);
    await vi.waitFor(() => expect(bodiesOf("scans.impact")).toHaveLength(1));
    expect(bodiesOf("scans.impact")[0]).toEqual({ project: 1, base: 9 });
  });
});

describe("ChangeScreen, without an answer", () => {
  it("says that two scans are needed when the project has fewer", async () => {
    serve({
      "snapshots.list": () => answer({ ...SNAPSHOTS, snapshots: SNAPSHOTS.snapshots.slice(0, 1) }),
    });
    render(() => <ChangeScreen />);
    expect(await screen.findByText(/fewer than two snapshots/)).toBeInTheDocument();
    expect(bodiesOf("scans.impact")).toHaveLength(0);
  });

  it("names the code of a failed comparison", async () => {
    serveChange({ "scans.impact": () => answer({ code: "CMP-301" }, 409) });
    compareScans(1, 7, 9);
    render(() => <ChangeScreen />);
    expect(await screen.findByRole("alert")).toHaveTextContent("CMP-301");
  });

  it("offers no full scan button when the naming rules differ, only the copy button", async () => {
    serveChange({
      "scans.impact": () => answer({ code: "CMP-301" }, 409),
      "projects.rescan": () => answer({}),
    });
    compareScans(1, 7, 9);
    render(() => <ChangeScreen />);
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("CMP-301");
    expect(within(alert).getByRole("button", { name: "Copy details" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Start full scan" })).toBeNull();
    expect(alert).toHaveTextContent('on the tab "Scan" of the project start a full scan');
    expect(bodiesOf("projects.rescan")).toHaveLength(0);
  });

  it("drops the failure of a picked pair when the project changes", async () => {
    let failing = true;
    serveChange({
      "scans.impact": () => (failing ? answer({ code: "CMP-301" }, 409) : answer(ANSWER)),
    });
    compareScans(1, 7, 9);
    render(() => <ChangeScreen />);
    expect(await screen.findByRole("alert")).toHaveTextContent("CMP-301");
    failing = false;
    openProject(2);
    await vi.waitFor(() => expect(bodiesOf("scans.impact")).toHaveLength(2));
    expect(bodiesOf("scans.impact")[1]).toEqual({ project: 2 });
    await vi.waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
  });

  it("shows a calm hint, no error, when the default pair has different naming rules", async () => {
    serveChange({ "scans.impact": () => answer({ code: "CMP-301" }, 409) });
    render(() => <ChangeScreen />);
    expect(await screen.findByText(/has no matching base yet/)).toBeInTheDocument();
    expect(screen.queryByRole("alert")).toBeNull();
    await vi.waitFor(() => expect(screen.getByLabelText("Target (after)")).toHaveValue("9"));
  });

  it("keeps the calm hint when a scan ends while the screen asks for a base", async () => {
    serveChange({ "scans.impact": () => answer({ code: "CMP-301" }, 409) });
    render(() => <ChangeScreen />);
    expect(await screen.findByText(/has no matching base yet/)).toBeInTheDocument();
    notifyDataChanged(1);
    await waitFor(() => expect(bodiesOf("scans.impact")).toHaveLength(2), {
      timeout: MERGE_MS * 10,
    });
    // Nothing was picked: the registry decides again, so the request names no scan.
    expect(bodiesOf("scans.impact")[1]).toEqual({ project: 1 });
    expect(await screen.findByText(/has no matching base yet/)).toBeInTheDocument();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("keeps the calm hint when the filter changes while the screen asks for a base", async () => {
    serveChange({ "scans.impact": () => answer({ code: "CMP-301" }, 409) });
    render(() => <ChangeScreen />);
    expect(await screen.findByText(/has no matching base yet/)).toBeInTheDocument();
    patchFilter({ query: "cart" });
    reloadForFilter(1);
    await waitFor(() => expect(bodiesOf("scans.impact")).toHaveLength(2));
    expect(bodiesOf("scans.impact")[1]).not.toHaveProperty("target");
    expect(await screen.findByText(/has no matching base yet/)).toBeInTheDocument();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("keeps the copy button for a technical failure", async () => {
    serveChange({ "scans.impact": () => answer({ code: "CMP-201" }, 409) });
    render(() => <ChangeScreen />);
    const alert = await screen.findByRole("alert");
    expect(within(alert).getByRole("button", { name: "Copy details" })).toBeInTheDocument();
    expect(within(alert).queryByRole("button", { name: "Start full scan" })).toBeNull();
  });

  it("asks for a project first", () => {
    openProject(0);
    fetchMock.mockReset();
    render(() => <ChangeScreen />);
    expect(screen.getByText(/Pick a project first/)).toBeInTheDocument();
  });
});

const METRICS: MetricsAnswer = {
  schema: 1,
  project: 1,
  base: ANSWER.base,
  target: ANSWER.target,
  level: "member",
  looked_at: 10,
  worse: {
    total: 1,
    is_cut: false,
    items: [
      {
        name: "Shop.Checkout.Total",
        kind: "method",
        path: "src/Checkout.cs",
        verdict: "mixed",
        crosses: true,
        moves: [
          { metric: "cc", from: 6, to: 14, direction: "worse", crossing: "into_poor" },
          { metric: "loc", from: 22, to: 47, direction: "grew", crossing: null },
        ],
      },
    ],
  },
  better: {
    total: 2,
    is_cut: false,
    items: [
      {
        name: "Shop.Checkout.Total",
        kind: "method",
        path: "src/Checkout.cs",
        verdict: "mixed",
        crosses: false,
        moves: [{ metric: "mi", from: 49.5, to: 61, direction: "better", crossing: null }],
      },
      {
        name: "Shop.Legacy.Run",
        kind: "method",
        path: "src/Legacy.cs",
        verdict: "better",
        crosses: true,
        moves: [{ metric: "cc", from: 15, to: 9, direction: "better", crossing: "out_of_poor" }],
      },
    ],
  },
  is_cut: false,
};

describe("ChangeScreen, view Metrics", () => {
  it("reads the metrics of the compared pair and shows both lists with their moves", async () => {
    serveChange({ "scans.metrics": () => answer(METRICS) });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: "Metrics" }));
    expect(await screen.findByText("Got worse", { selector: "h2" })).toBeInTheDocument();
    expect(bodiesOf("scans.metrics")).toEqual([
      { project: 1, base: 8, target: 9, level: "member" },
    ]);
    const worse = within(screen.getByRole("region", { name: "Got worse" }));
    expect(worse.getAllByText("Total")).toHaveLength(2);
    expect(worse.getByText("6 → 14")).toBeInTheDocument();
    expect(worse.getByText("+8")).toBeInTheDocument();
    expect(worse.getByText("past the limit")).toBeInTheDocument();
    const better = within(screen.getByRole("region", { name: "Got better" }));
    expect(better.getByText("49.5 → 61")).toBeInTheDocument();
    expect(better.getByText("−6")).toBeInTheDocument();
    expect(better.getByText("back under the limit")).toBeInTheDocument();
    expect(screen.getByText("objects, 1 past a limit")).toBeInTheDocument();
    expect(screen.getByText("not listed")).toBeInTheDocument();
    expect(screen.getByText("new 1 · removed 1")).toBeInTheDocument();
  });

  it("narrows the lists to one metric and reads again for another level", async () => {
    serveChange({ "scans.metrics": () => answer(METRICS) });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: "Metrics" }));
    await screen.findByText("Run");
    fireEvent.click(screen.getByRole("button", { name: "Maintainability" }));
    expect(screen.queryByText("Run")).not.toBeInTheDocument();
    expect(screen.queryByText("+8")).not.toBeInTheDocument();
    expect(screen.getByText("49.5 → 61")).toBeInTheDocument();
    fireEvent.change(screen.getByRole("combobox", { name: "Level" }), {
      target: { value: "type" },
    });
    await screen.findByText("Got worse", { selector: "h2" });
    expect(bodiesOf("scans.metrics").at(-1)).toMatchObject({ level: "type" });
  });

  it("sorts a list by a column head and offers a handle for every column", async () => {
    serveChange({ "scans.metrics": () => answer(METRICS) });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: "Metrics" }));
    const worse = within(await screen.findByRole("region", { name: "Got worse" }));
    const names = () =>
      worse
        .getAllByRole("row")
        .slice(1)
        .map((row) => row.querySelectorAll("td")[3]?.textContent);
    expect(names()).toEqual(["Complexity", "Lines"]);
    fireEvent.click(worse.getByRole("button", { name: "Metric" }));
    expect(names()).toEqual(["Complexity", "Lines"]);
    fireEvent.click(worse.getByRole("button", { name: "Metric" }));
    expect(names()).toEqual(["Lines", "Complexity"]);
    expect(worse.getAllByRole("columnheader")).toHaveLength(6);
  });

  it("asks the server to sort a list before it cuts it, when its sort changes", async () => {
    serveChange({ "scans.metrics": () => answer(METRICS) });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: "Metrics" }));
    const worse = within(await screen.findByRole("region", { name: "Got worse" }));
    fireEvent.click(worse.getByRole("button", { name: "Metric" }));
    await waitFor(() =>
      expect(bodiesOf("scans.metrics").at(-1)).toMatchObject({
        sort_worse: { column: "metric", descending: false },
      }),
    );
    expect(bodiesOf("scans.metrics").at(-1)).not.toHaveProperty("sort_better");
  });

  it("greys out the metrics that members do not have, with the reason, and resets the choice", async () => {
    serveChange({ "scans.metrics": () => answer(METRICS) });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: "Metrics" }));
    const level = await screen.findByRole("combobox", { name: "Level" });
    fireEvent.change(level, { target: { value: "type" } });
    await waitFor(() => expect(screen.getByRole("button", { name: "Coupling out" })).toBeEnabled());
    fireEvent.click(screen.getByRole("button", { name: "Coupling out" }));
    fireEvent.change(level, { target: { value: "member" } });
    const coupling = await screen.findByRole("button", { name: "Coupling out" });
    expect(coupling).toBeDisabled();
    expect(coupling).toHaveAttribute("title", expect.stringContaining("types and modules"));
    expect(screen.getByRole("button", { name: "Stability" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "All" })).toHaveAttribute("aria-pressed", "true");
  });

  it("says how many of the objects are listed when a list was cut", async () => {
    const cut = { ...METRICS, worse: { ...METRICS.worse, total: 40, is_cut: true } };
    serveChange({ "scans.metrics": () => answer(cut) });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: "Metrics" }));
    expect(await screen.findByText("1 of 1 listed (40 in all)")).toBeInTheDocument();
  });

  it("says so when nothing moved by its threshold", async () => {
    const none = { ...METRICS, worse: { total: 0, is_cut: false, items: [] } };
    serveChange({
      "scans.metrics": () => answer({ ...none, better: { total: 0, is_cut: false, items: [] } }),
    });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: "Metrics" }));
    expect(await screen.findByText("No object moved by its threshold.")).toBeInTheDocument();
  });

  it("shows the failure of the read with its code", async () => {
    serveChange({
      "scans.metrics": () => answer({ code: "CMP-201", message: "x", retryable: false }, 400),
    });
    render(() => <ChangeScreen />);
    fireEvent.click(await screen.findByRole("tab", { name: "Metrics" }));
    expect(await screen.findByRole("alert")).toBeInTheDocument();
    const copy = screen.getByRole("button", { name: "Copy as Markdown" });
    expect(copy).toBeDisabled();
    expect(copy).toHaveAttribute("title", expect.stringContaining("could not be read"));
  });
});

describe("ChangeScreen, jump to the explorer", () => {
  it("shows the short name and the owner in a column of its own", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    const grid = await screen.findByRole("grid", { name: "Symbols the change touches" });
    expect(within(grid).getByRole("button", { name: /Round/ })).toHaveTextContent(/^Round$/);
    expect(within(grid).getByRole("columnheader", { name: /Path/ })).toBeInTheDocument();
    expect(within(grid).getAllByText("Price").length).toBeGreaterThan(0);
  });

  it("looks the symbol up by its name in the newest scan and opens it in the explorer", async () => {
    serveChange({
      "explorer.locate": () => answer({ symbol: { id: 77, kind: "method" } }),
      "explorer.symbol": () => answer({ breadcrumb: [{ id: 70, name: "Price", kind: "class" }] }),
    });
    render(() => <ChangeScreen />);
    const grid = await screen.findByRole("grid", { name: "Symbols the change touches" });
    fireEvent.click(within(grid).getByTitle("Show Price.Round in the explorer"));
    await waitFor(() => expect(pendingFocus()).toEqual({ type: 70, member: 77, kind: "method" }));
    expect(bodiesOf("explorer.locate")).toEqual([{ project: 1, name: "Price.Round" }]);
  });

  it("greys out a removed symbol with the reason and says so when a symbol is not in the newest scan", async () => {
    serveChange({ "explorer.locate": () => answer({ symbol: null }) });
    render(() => <ChangeScreen />);
    const grid = await screen.findByRole("grid", { name: "Symbols the change touches" });
    const gone = within(grid).getByTitle(/Not in the last snapshot.*LegacyPricing.Calculate/);
    expect(gone).toBeDisabled();
    fireEvent.click(within(grid).getByTitle("Show Price.Round in the explorer"));
    expect(
      await screen.findByText(/"Price.Round" is not in the last snapshot/),
    ).toBeInTheDocument();
  });

  it("reports a failed lookup as a failure, not as a missing symbol", async () => {
    serveChange({ "explorer.locate": () => new Response("{}", { status: 500 }) });
    render(() => <ChangeScreen />);
    const grid = await screen.findByRole("grid", { name: "Symbols the change touches" });
    fireEvent.click(within(grid).getByTitle("Show Price.Round in the explorer"));
    expect(await screen.findByRole("alert")).toBeInTheDocument();
    expect(screen.queryByText(/is not in the last snapshot/)).not.toBeInTheDocument();
  });

  it("lets the width of the table be changed with the separator", async () => {
    serveChange();
    render(() => <ChangeScreen />);
    await screen.findByRole("grid", { name: "Symbols the change touches" });
    const separator = screen.getByRole("separator", { name: /^Change width \(/ });
    fireEvent.keyDown(separator, { key: "ArrowRight" });
    expect(Number(separator.getAttribute("aria-valuenow"))).toBeGreaterThan(700);
  });
});

describe("ChangeScreen, state in the address and the history (ADR 0157)", () => {
  it("takes the search text from the address and writes a change back to it", async () => {
    window.history.replaceState(null, "", "/change?q=money");
    serveChange();
    render(() => <ChangeScreen />);
    const search = await screen.findByRole("searchbox", { name: SEARCH });
    expect(search).toHaveValue("money");
    fireEvent.input(search, { target: { value: "cash" } });
    await waitFor(() => expect(window.location.search).toContain("q=cash"));
  });

  it("keeps the selected row in the entry of the history", async () => {
    serveChange();
    const first = render(() => <ChangeScreen />);
    await screen.findByRole("grid", { name: "Symbols the change touches" });
    const rows = screen.getAllByRole("row").filter((row) => row.id !== "");
    const second = rows[1];
    expect(second).toBeDefined();
    fireEvent.click(second as HTMLElement);
    const state = window.history.state as { views: { change: { generation: number } } };
    expect(state.views.change.generation).toBeGreaterThan(0);
    first.unmount();
    resetChange();
    serveChange();
    render(() => <ChangeScreen />);
    await screen.findByRole("grid", { name: "Symbols the change touches" });
    expect(document.getElementById((second as HTMLElement).id)).toHaveAttribute(
      "aria-selected",
      "true",
    );
  });

  it("ignores scans in the address that the project does not have", async () => {
    window.history.replaceState(null, "", "/change?base=9991&target=9992");
    serveChange();
    render(() => <ChangeScreen />);
    await screen.findByRole("grid", { name: "Symbols the change touches" });
    const base = screen.getByLabelText("Base (before)") as HTMLSelectElement;
    expect(base.value).not.toBe("9991");
    await waitFor(() => expect(window.location.search).not.toContain("9991"));
  });
});

describe("ChangeScreen, a scan that ends while it is open (ADR 0275)", () => {
  it("reads the newest pair again without a wait, and keeps the pair the user picked", async () => {
    resetDataVersions();
    serveChange();
    render(() => <ChangeScreen />);
    expect(await screen.findByText("changed symbols")).toBeInTheDocument();
    const before = bodiesOf("scans.impact").length;
    notifyDataChanged(1);
    await waitFor(() => expect(bodiesOf("scans.impact").length).toBe(before + 1), {
      timeout: MERGE_MS * 10,
    });
    // Nothing was picked: the registry decides again, so the request names no scan.
    expect(bodiesOf("scans.impact").at(-1)).not.toHaveProperty("base");
    // The screen kept showing its figures while it read.
    expect(screen.getByText("changed symbols")).toBeInTheDocument();
  });
});
