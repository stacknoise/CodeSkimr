import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";

const rows = vi.hoisted(() => vi.fn());
const jump = vi.hoisted(() => vi.fn());

vi.mock("../projects/projects", () => ({ projects: rows }));
vi.mock("../change/jump", () => ({
  showInExplorer: jump,
  jumpMissing: () => null,
  jumpFailure: () => null,
}));

import { setLanguage } from "../../shared/i18n/i18n";
import { openProject } from "../../shared/project/active";
import { searchPick } from "../search/search";
import { answer, fetchMock, useServerSession } from "../../tests/commands";
import { LookupScreen } from "./LookupScreen";
import { resetLookup } from "./lookup";
import type { ConstantsAnswer, SimilarAnswer } from "./types";

useServerSession();

const SNAPSHOT = { id: 12, age_seconds: 5 };
const CONSTANTS: ConstantsAnswer = {
  snapshot: SNAPSHOT,
  constants: [
    {
      id: 1,
      name: "TIMEOUT_SECONDS",
      qualified_name: "Defaults.TIMEOUT_SECONDS",
      path: "src/net/defaults.rs",
      signature: "pub const TIMEOUT_SECONDS: u64 = 30;",
    },
    {
      id: 2,
      name: "REQUEST_TIMEOUT",
      qualified_name: "Http.REQUEST_TIMEOUT",
      path: "src/web/http.ts",
      signature: null,
    },
  ],
  keys: [{ name: "server.timeout_seconds", kind: "config", path: "config/default.toml", line: 14 }],
  keys_searched: true,
  notice: null,
};
const SIMILAR: SimilarAnswer = {
  snapshot: SNAPSHOT,
  min_similarity_percent: 60,
  matches: [
    {
      id: 5,
      qualified_name: "Report.add_up",
      kind: "method",
      path: "src/report/add.rs",
      line: 12,
      end_line: 27,
      similarity_percent: 81,
    },
    {
      id: 6,
      qualified_name: "Totals.sum_positive",
      kind: "function",
      path: "src/stats/totals.rs",
      line: 41,
      end_line: 58,
      similarity_percent: 94,
    },
  ],
  notice: null,
};

function serve(body: unknown, status = 200) {
  fetchMock.mockImplementation(() => Promise.resolve(answer(body, status)));
}

/** Looks for constants: types the query and presses "Search". */
function searchConstants(query: string) {
  fireEvent.input(screen.getByRole("searchbox"), { target: { value: query } });
  fireEvent.click(screen.getByRole("button", { name: "Search" }));
}

/** The body of the n-th request of the screen. */
const sent = (call = 0) => JSON.parse(String(fetchMock.mock.calls[call]?.[1]?.body));

/** The body of the request of the question "similar code". */
const sentSimilar = () =>
  sent(fetchMock.mock.calls.findIndex((call) => /search\.similar$/.test(String(call[0]))));

function names(table: string): (string | null | undefined)[] {
  const body = within(screen.getByRole("table", { name: table })).getAllByRole("rowgroup")[1];
  return within(body as HTMLElement)
    .getAllByRole("row")
    .map((row) => within(row).getAllByRole("cell")[0]?.textContent);
}

beforeEach(() => {
  resetLookup();
  jump.mockReset();
  openProject(7);
  setLanguage("en");
  rows.mockReturnValue([
    {
      id: 7,
      name: "app",
      kind: "folder",
      location: "/work/app",
      languages: [{ language: "typescript" }, { language: "csharp" }, { language: "rust" }],
    },
  ]);
});

describe("the tab Constants and keys", () => {
  it("keeps the button off until a name is typed, and says why", () => {
    render(() => <LookupScreen />);
    const find = screen.getByRole("button", { name: "Search" });
    expect(find).toBeDisabled();
    expect(find).toHaveAttribute("title", "Enter a part of the name first.");
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it("asks for the project and shows the constants and the keys", async () => {
    serve(CONSTANTS);
    render(() => <LookupScreen />);
    searchConstants(" timeout ");
    await screen.findByText("TIMEOUT_SECONDS");
    expect(fetchMock.mock.calls[0]?.[0]).toMatch(/search\.constants$/);
    expect(sent()).toEqual({
      project: 7,
      query: "timeout",
    });
    expect(screen.getByText(/2 constants, 1 key · Last scan/)).toBeInTheDocument();
    expect(screen.getByText("config/default.toml:14")).toBeInTheDocument();
    expect(screen.getByText("Configuration")).toBeInTheDocument();
  });

  it("shows the answer of every search, not only of the first", async () => {
    serve(CONSTANTS);
    render(() => <LookupScreen />);
    searchConstants("timeout");
    await screen.findByText("TIMEOUT_SECONDS");
    await waitFor(() => expect(screen.getByRole("button", { name: "Search" })).toBeEnabled());
    serve({
      ...CONSTANTS,
      constants: [
        {
          ...CONSTANTS.constants[0],
          id: 3,
          name: "ORDERS_ROUTE",
          qualified_name: "Orders.ORDERS_ROUTE",
        },
      ],
    });
    searchConstants("route");
    await screen.findByText("ORDERS_ROUTE");
    expect(screen.queryByText("TIMEOUT_SECONDS")).not.toBeInTheDocument();
  });

  it("shows the path of a constant in a column of its own", async () => {
    serve(CONSTANTS);
    render(() => <LookupScreen />);
    searchConstants("timeout");
    await screen.findByText("TIMEOUT_SECONDS");
    const table = within(screen.getByRole("table", { name: "Constants with this name" }));
    expect(table.getByRole("columnheader", { name: /Path/ })).toBeInTheDocument();
    expect(table.getByText("Defaults")).toBeInTheDocument();
    expect(table.getByText("Http")).toBeInTheDocument();
  });

  it("sorts a table by a column and takes the sort away with the third press", async () => {
    serve(CONSTANTS);
    render(() => <LookupScreen />);
    searchConstants("timeout");
    await screen.findByText("TIMEOUT_SECONDS");
    const table = "Constants with this name";
    const server = ["TIMEOUT_SECONDS", "REQUEST_TIMEOUT"];
    expect(names(table)).toEqual(server);
    const press = () =>
      fireEvent.click(
        within(screen.getByRole("table", { name: table })).getByRole("button", { name: /Name/ }),
      );
    press();
    expect(names(table)).toEqual([...server].reverse());
    press();
    expect(names(table)).toEqual(server);
    press();
    expect(names(table)).toEqual(server);
  });

  it("shows a constant in the explorer", async () => {
    serve(CONSTANTS);
    render(() => <LookupScreen />);
    searchConstants("timeout");
    fireEvent.click(await screen.findByRole("button", { name: "REQUEST_TIMEOUT" }));
    expect(jump).toHaveBeenCalledWith(7, "Http.REQUEST_TIMEOUT", "constant");
  });

  it("says that keys were not searched, and what an empty result means", async () => {
    serve({ ...CONSTANTS, constants: [], keys: [], keys_searched: false });
    render(() => <LookupScreen />);
    searchConstants("none");
    await screen.findByText(/No constant has this name/);
    expect(screen.getByText(/Keys are only searched if/)).toBeInTheDocument();
  });

  it("names the code of a failure", async () => {
    serve({ code: "MCP-203", message: "x" }, 409);
    render(() => <LookupScreen />);
    searchConstants("timeout");
    expect(await screen.findByRole("alert")).toHaveTextContent("MCP-203");
  });
});

describe("the tab Similar code", () => {
  const open = () => fireEvent.click(screen.getByRole("tab", { name: "Similar code" }));

  it("needs code and a language first, and lists the languages alphabetically", () => {
    render(() => <LookupScreen />);
    open();
    const find = screen.getByRole("button", { name: "Search" });
    expect(find).toHaveAttribute("title", "Paste some code first.");
    fireEvent.input(screen.getByRole("textbox"), { target: { value: "int a;" } });
    expect(find).toHaveAttribute("title", "Choose the language of the code first.");
    const options = within(screen.getByRole("combobox")).getAllByRole("option");
    expect(options.map((option) => option.textContent)).toEqual([
      "Choose a language",
      "C#",
      "Rust",
      "TypeScript",
    ]);
  });

  it("sends the code with its language and shows the matches", async () => {
    serve(SIMILAR);
    render(() => <LookupScreen />);
    open();
    fireEvent.input(screen.getByRole("textbox"), { target: { value: "int a;" } });
    fireEvent.change(screen.getByRole("combobox"), { target: { value: "csharp" } });
    fireEvent.click(screen.getByRole("button", { name: "Search" }));
    await screen.findByText("add_up");
    expect(sent()).toEqual({
      project: 7,
      snippet: "int a;",
      language: "csharp",
    });
    expect(screen.getByText("94 %")).toBeInTheDocument();
    expect(screen.getByText("12-27")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "sum_positive" }));
    expect(jump).toHaveBeenCalledWith(7, "Totals.sum_positive", "function");
  });

  it("starts from a function of the project and keeps the answer across tabs", async () => {
    serve(SIMILAR);
    render(() => <LookupScreen />);
    open();
    fireEvent.click(screen.getByRole("button", { name: "Function of the project" }));
    fireEvent.input(screen.getByRole("combobox"), { target: { value: "Cart.Total" } });
    fireEvent.click(screen.getByRole("button", { name: "Search" }));
    await screen.findByText("add_up");
    expect(sentSimilar()).toEqual({
      project: 7,
      symbol: "Cart.Total",
    });
    fireEvent.click(screen.getByRole("tab", { name: "Constants and keys" }));
    open();
    expect(screen.getByText("add_up")).toBeInTheDocument();
  });

  it("lets a function be chosen in the search and starts the question with its full name", async () => {
    serve(SIMILAR);
    render(() => <LookupScreen />);
    open();
    fireEvent.click(screen.getByRole("button", { name: "Function of the project" }));
    fireEvent.click(screen.getByRole("button", { name: "Choose function" }));
    const request = searchPick();
    expect(request).not.toBeNull();
    request?.onPick({
      id: 3,
      name: "Total",
      qualified_name: "Shop.Cart.Total",
      kind: "method",
      path: "src/cart.ts",
      parent: null,
      project: 7,
      project_name: "app",
    });
    await screen.findByText("add_up");
    expect(sentSimilar()).toEqual({ project: 7, symbol: "Shop.Cart.Total" });
    expect((screen.getByRole("combobox") as HTMLInputElement).value).toBe("Total");
  });

  it("lists the functions for a short name and starts the question with the chosen one", async () => {
    const hit = (id: number, name: string, kind: string) => ({
      id,
      name,
      qualified_name: `web.src.util.format.${name}`,
      kind,
      path: "web/src/util/format.ts",
      parent: null,
      project: 7,
      project_name: "app",
    });
    fetchMock.mockImplementation((url: unknown) =>
      Promise.resolve(
        /search\.query$/.test(String(url))
          ? answer({
              hits: [hit(1, "Money", "class"), hit(2, "formatMoney", "function")],
              files: [],
              snapshot: SNAPSHOT,
            })
          : answer(SIMILAR),
      ),
    );
    render(() => <LookupScreen />);
    open();
    fireEvent.click(screen.getByRole("button", { name: "Function of the project" }));
    const field = screen.getByRole("combobox");
    fireEvent.focus(field);
    fireEvent.input(field, { target: { value: "formatMo" } });
    const options = await screen.findAllByRole("option");
    expect(options).toHaveLength(1);
    expect(options[0]).toHaveTextContent("formatMoney");
    fireEvent.keyDown(field, { key: "Enter" });
    await screen.findByText("add_up");
    expect((field as HTMLInputElement).value).toBe("formatMoney");
    expect(sentSimilar()).toEqual({ project: 7, symbol: "web.src.util.format.formatMoney" });
  });

  it("lists the functions when the search is started with a part of a name", async () => {
    const hit = (id: number, name: string) => ({
      id,
      name,
      qualified_name: `app.${name}`,
      kind: "function",
      path: "app.ts",
      parent: null,
      project: 7,
      project_name: "app",
    });
    fetchMock.mockImplementation((url: unknown) => {
      const text = String(url);
      if (/search\.similar$/.test(text))
        return Promise.resolve(answer({ code: "MCP-202", message: "x" }, 404));
      return Promise.resolve(
        answer({ hits: [hit(1, "lineCount"), hit(2, "Line")], files: [], snapshot: SNAPSHOT }),
      );
    });
    render(() => <LookupScreen />);
    open();
    fireEvent.click(screen.getByRole("button", { name: "Function of the project" }));
    fireEvent.input(screen.getByRole("combobox"), { target: { value: "Line" } });
    fireEvent.click(screen.getByRole("button", { name: "Search" }));
    expect(await screen.findAllByRole("option")).toHaveLength(2);
    expect(screen.getByText(/Several functions match/)).toBeInTheDocument();
  });

  it("does not look a chosen function up again when the server does not know its name", async () => {
    const found = {
      id: 3,
      name: "Total",
      qualified_name: "Shop.Cart.Total",
      kind: "function",
      path: "cart.ts",
      parent: null,
      project: 7,
      project_name: "app",
    };
    fetchMock.mockImplementation((url: unknown) =>
      Promise.resolve(
        /search\.similar$/.test(String(url))
          ? answer({ code: "MCP-202", message: "x" }, 404)
          : answer({ hits: [found], files: [], snapshot: SNAPSHOT }),
      ),
    );
    render(() => <LookupScreen />);
    open();
    fireEvent.click(screen.getByRole("button", { name: "Function of the project" }));
    fireEvent.click(screen.getByRole("button", { name: "Choose function" }));
    searchPick()?.onPick(found);
    await screen.findByRole("alert");
    const asked = (pattern: RegExp) =>
      fetchMock.mock.calls.filter(([url]) => pattern.test(String(url))).length;
    expect(asked(/search\.similar$/)).toBe(1);
    expect(asked(/search\.query$/)).toBe(0);
  });

  it("drops the language when the project changes to one without it", () => {
    render(() => <LookupScreen />);
    open();
    fireEvent.change(screen.getByRole("combobox"), { target: { value: "csharp" } });
    expect(screen.getByRole("combobox")).toHaveValue("csharp");
    rows.mockReturnValue([
      {
        id: 8,
        name: "web",
        kind: "folder",
        location: "/work/web",
        languages: [{ language: "rust" }],
      },
    ]);
    openProject(8);
    expect(screen.getByRole("combobox")).toHaveValue("");
  });
});
