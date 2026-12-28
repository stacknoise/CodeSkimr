import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { closeProject, openProject } from "../../shared/project/active";
import { MemberTable } from "./MemberTable";
import { setMemberSort } from "./explorer";
import type { MemberRow, SymbolInfo } from "./types";

const PROJECT = 5;
const NOW_SECONDS = Math.floor(Date.now() / 1000);
const DAY = 86_400;

useServerSession();

beforeEach(() => {
  setMemberSort(null);
  closeProject(PROJECT);
  openProject(PROJECT);
});

const member = (id: number, name: string, first: number): MemberRow => ({
  id,
  name,
  qualified_name: name,
  kind: "method",
  visibility: "public",
  signature: null,
  parameters: [],
  complexity: null,
  complexity_rating: null,
  usages: 0,
  first_line: first,
  last_line: first + 3,
});

const info = (...members: MemberRow[]): SymbolInfo =>
  ({
    snapshot: 1,
    id: 9,
    name: "Order",
    qualified_name: "Order",
    kind: "class",
    visibility: "public",
    is_static: false,
    path: "src/order.rs",
    language: "rust",
    first_line: 1,
    last_line: 50,
    signature: null,
    doc: null,
    layer: null,
    breadcrumb: [],
    metrics: [],
    members,
  }) as SymbolInfo;

const TYPE = info(member(1, "place", 10), member(2, "cancel", 20), member(3, "legacy", 30));
const MONTHS = [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 2];

function served(enabled = true, blame: Record<string, unknown> = { state: "busy", symbols: [] }) {
  serve({
    "git_history.blame": () => answer(blame),
    "git_history.symbols": () =>
      answer({
        enabled,
        symbols: enabled
          ? [
              { id: 1, last: NOW_SECONDS - 3 * DAY, changes: 23, months: MONTHS },
              { id: 2, last: NOW_SECONDS - 60 * DAY, changes: 40, months: MONTHS },
              { id: 3, last: null, changes: 0, months: MONTHS.map(() => 0) },
            ]
          : [],
      }),
  });
}

describe("the history columns of the member table", () => {
  it("asks once for all members with their lines and shows the three columns", async () => {
    served();
    render(() => <MemberTable info={TYPE} thresholds={null} onPick={() => undefined} />);
    expect(await screen.findByRole("columnheader", { name: /Last changed/ })).toBeTruthy();
    expect(screen.getByRole("columnheader", { name: /Changes 12 mo\./ })).toBeTruthy();
    expect(screen.getByRole("columnheader", { name: /Trend/ })).toBeTruthy();
    expect(bodyOf("git_history.symbols")).toEqual({
      project: PROJECT,
      path: "src/order.rs",
      symbols: [
        { id: 1, first_line: 10, last_line: 13 },
        { id: 2, first_line: 20, last_line: 23 },
        { id: 3, first_line: 30, last_line: 33 },
      ],
    });
    expect(screen.getByText("23")).toBeTruthy();
    expect(screen.getAllByRole("img", { name: /Commits per month/ })).toHaveLength(3);
  });

  it("sorts by the changes of 12 months, the largest first, with the unknown last", async () => {
    served();
    render(() => <MemberTable info={TYPE} thresholds={null} onPick={() => undefined} />);
    fireEvent.click(await screen.findByRole("button", { name: /Changes 12 mo\./ }));
    const names = () => screen.getAllByRole("button", { name: /place|cancel|legacy/ });
    await waitFor(() =>
      expect(names().map((item) => item.textContent?.trim())).toEqual([
        expect.stringContaining("cancel"),
        expect.stringContaining("place"),
        expect.stringContaining("legacy"),
      ]),
    );
  });

  it("has no columns of the history while the project does not read it", async () => {
    served(false);
    render(() => <MemberTable info={TYPE} thresholds={null} onPick={() => undefined} />);
    await screen.findByRole("columnheader", { name: /Name/ });
    await waitFor(() => expect(bodyOf("git_history.symbols")).toBeTruthy());
    expect(screen.queryByRole("columnheader", { name: /Last changed/ })).toBeNull();
  });

  it("names the main author with the share in a column of its own, sorted by the name", async () => {
    served(true, {
      state: "ready",
      symbols: [
        { id: 1, author: "Mara", share: 61 },
        { id: 2, author: "Jonas", share: 75 },
        { id: 3, author: null, share: 0 },
      ],
    });
    render(() => <MemberTable info={TYPE} thresholds={null} onPick={() => undefined} />);
    await screen.findByText("Jonas (75 %)");
    expect(screen.getByText("Mara (61 %)")).toBeTruthy();
    expect(bodyOf("git_history.blame")).toEqual(bodyOf("git_history.symbols"));
    fireEvent.click(screen.getByRole("button", { name: /Main author/ }));
    const names = () => screen.getAllByRole("button", { name: /place|cancel|legacy/ });
    await waitFor(() =>
      expect(names().map((item) => item.textContent?.trim())).toEqual([
        expect.stringContaining("cancel"),
        expect.stringContaining("place"),
        expect.stringContaining("legacy"),
      ]),
    );
  });

  it("shows the dash in the author column while the blame is not ready", async () => {
    served();
    render(() => <MemberTable info={TYPE} thresholds={null} onPick={() => undefined} />);
    await screen.findByRole("columnheader", { name: /Main author/ });
    await waitFor(() => expect(bodyOf("git_history.blame")).toBeTruthy());
    expect(screen.queryByText(/ %\)/)).toBeNull();
  });
});
