import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it, vi } from "vitest";
import { currentPath, navigate } from "../../app/router";
import { setLanguage } from "../../shared/i18n/i18n";
import { activeProject, openProject } from "../../shared/project/active";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { ORDER } from "../../tests/explorer";
import { pendingFocus, requestFocus, type TypeFocus } from "../../shared/navigation/navigation";
import { useSearchShortcut } from "./keys";
import { QuickSearch } from "./QuickSearch";
import { SearchField } from "./SearchField";
import { closeSearch, openSearch } from "./search";
import type { AnswerHit, Hit } from "./types";

const CART: Hit = {
  id: 4,
  name: "Cart",
  kind: "class",
  qualified_name: "Shop.Cart",
  path: "src/Cart.cs",
  parent: 2,
  project: 1,
  project_name: "shop",
};
const ADD: Hit = {
  id: 9,
  name: "AddItem",
  kind: "method",
  qualified_name: "Shop.Cart.AddItem",
  path: "src/Cart.cs",
  parent: 4,
  project: 1,
  project_name: "shop",
};

useServerSession();
afterEach(() => {
  closeSearch();
  requestFocus(null);
  navigate("/");
});

function shown(hits: Hit[] = [CART, ADD], snapshot: number | null = 1) {
  openProject(1);
  serve({ "search.query": () => answer({ files: [], snapshot, hits }) });
  const view = render(() => {
    useSearchShortcut(openSearch);
    return <QuickSearch />;
  });
  openSearch();
  return view;
}

/** Renders the search for a project whose hits are `Cart` (with the id of `ORDER`) and `AddItem`;
 * `more` serves the other commands. */
function previewed(more: Parameters<typeof serve>[0]) {
  openProject(1);
  serve({
    "search.query": () =>
      answer({ files: [], snapshot: 1, hits: [{ ...CART, id: ORDER.id }, ADD] }),
    ...more,
  });
  render(() => <QuickSearch />);
  openSearch();
}

/** Replaces the clipboard of the page and renders the search with two hits, typed and listed. */
async function withClipboard() {
  const writeText = vi.fn().mockResolvedValue(undefined);
  vi.stubGlobal("navigator", { clipboard: { writeText } });
  shown();
  type("cart");
  await screen.findAllByRole("option");
  return writeText;
}

const input = () => screen.getByRole("combobox");
const type = (text: string) => fireEvent.input(input(), { target: { value: text } });

describe("the quick search", () => {
  it("opens with Ctrl+K and closes with Esc", async () => {
    shown();
    closeSearch();
    expect(screen.queryByRole("dialog")).toBeNull();
    fireEvent.keyDown(document.body, { key: "k", ctrlKey: true });
    expect(await screen.findByRole("dialog")).toBeTruthy();
    fireEvent.keyDown(input(), { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("asks to open a project first", () => {
    render(() => <QuickSearch />);
    openProject(null as unknown as number);
    openSearch();
    expect(screen.getByText(/Open a project first/)).toBeTruthy();
  });

  it("groups the hits, marks the match and counts them", async () => {
    shown();
    type("cart");
    expect(await screen.findByText("2 hits", { exact: false })).toBeTruthy();
    const list = screen.getByRole("listbox");
    expect(within(list).getByText("Types")).toBeTruthy();
    expect(within(list).getByText("Members")).toBeTruthy();
    expect(list.querySelector("mark")?.textContent).toBe("Cart");
    expect(screen.getAllByRole("option")).toHaveLength(2);
  });

  it("shows the chosen hit in the preview", async () => {
    shown();
    type("cart");
    await screen.findAllByRole("option");
    const preview = screen.getByRole("complementary");
    expect(within(preview).getByText("Shop.Cart")).toBeTruthy();
    expect(within(preview).getByText("src/Cart.cs")).toBeTruthy();
  });

  it("shows the documentation and three numbers of the chosen hit", async () => {
    previewed({ "explorer.symbol": () => answer(ORDER) });
    type("order");
    await screen.findAllByRole("option");
    const preview = screen.getByRole("complementary");
    expect(await within(preview).findByText("An order of a customer.")).toBeTruthy();
    const tile = (label: string) => within(preview).getByText(label).previousElementSibling;
    expect(tile("Lines of code")?.textContent).toBe("188");
    expect(tile("Members")?.textContent).toBe("2");
    expect(tile("Maintainability")?.textContent).toBe("25");
  });

  it("shows no details, and no error, for a hit that cannot be read", async () => {
    previewed({});
    type("order");
    await screen.findAllByRole("option");
    const preview = screen.getByRole("complementary");
    await waitFor(() =>
      expect(fetchMock.mock.calls.some(([path]) => String(path).includes("explorer.symbol"))).toBe(
        true,
      ),
    );
    expect(within(preview).queryByText("Lines of code")).toBeNull();
    expect(within(preview).getByText("Shop.Cart")).toBeTruthy();
  });

  it("drops the details of a hit that is no longer chosen", async () => {
    let release: (value: Response) => void = () => undefined;
    const late = new Promise<Response>((resolve) => (release = resolve));
    openProject(1);
    let symbols = 0;
    fetchMock.mockImplementation((path: string) => {
      if (path.endsWith("search.query")) {
        return Promise.resolve(
          answer({ files: [], snapshot: 1, hits: [{ ...CART, id: ORDER.id }, ADD] }),
        );
      }
      symbols += 1;
      return symbols === 1
        ? late
        : Promise.resolve(answer({ ...ORDER, id: ADD.id, doc: "Current documentation." }));
    });
    render(() => <QuickSearch />);
    openSearch();
    type("order");
    await screen.findAllByRole("option");
    fireEvent.keyDown(input(), { key: "ArrowDown" });
    expect(await screen.findByText("Current documentation.")).toBeTruthy();
    release(answer({ ...ORDER, doc: "Late documentation." }));
    await waitFor(() => expect(screen.queryByText("Late documentation.")).toBeNull());
    expect(screen.getByText("Current documentation.")).toBeTruthy();
  });

  it("tells how many symbols the index holds once a search has run", async () => {
    openProject(1);
    serve({
      "search.query": () => answer({ files: [], snapshot: 1, entries: 3007, hits: [CART] }),
    });
    render(() => <QuickSearch />);
    openSearch();
    expect(screen.queryByText(/entries/)).toBeNull();
    type("cart");
    expect(await screen.findByText("Index in memory · 3,007 entries")).toBeTruthy();
  });

  it("opens a type in the explorer with Enter", async () => {
    shown();
    type("cart");
    await screen.findAllByRole("option");
    fireEvent.keyDown(input(), { key: "Enter" });
    expect(pendingFocus()).toEqual({ type: 4, member: null, kind: null });
    expect(currentPath()).toBe("/explorer");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("opens a member within its type", async () => {
    shown();
    type("cart");
    await screen.findAllByRole("option");
    fireEvent.keyDown(input(), { key: "ArrowDown" });
    fireEvent.keyDown(input(), { key: "Enter" });
    expect(pendingFocus()).toEqual({ type: 4, member: 9, kind: "method" });
  });

  it("limits the list with a prefix and with Tab", async () => {
    shown();
    type("m:cart");
    await waitFor(() => expect(screen.getAllByRole("option")).toHaveLength(1));
    type("cart");
    fireEvent.keyDown(input(), { key: "Tab" });
    await waitFor(() => expect(screen.getAllByRole("option")).toHaveLength(1));
    expect(screen.getByRole("button", { name: "t: Types" }).getAttribute("aria-pressed")).toBe(
      "true",
    );
  });

  it("runs a command that was chosen with >", async () => {
    shown();
    type(">settings");
    await screen.findAllByRole("option");
    fireEvent.keyDown(input(), { key: "Enter" });
    expect(currentPath()).toBe("/settings");
  });

  it("copies the qualified name with Ctrl+C", async () => {
    const writeText = await withClipboard();
    fireEvent.keyDown(input(), { key: "c", ctrlKey: true });
    expect(writeText).toHaveBeenCalledWith("Shop.Cart");
    vi.unstubAllGlobals();
  });

  it("says when nothing was found", async () => {
    shown([]);
    type("zzz");
    expect(await screen.findByText("No hits.")).toBeTruthy();
  });

  it("says when the project has not been scanned", async () => {
    shown([], null);
    type("zzz");
    expect(await screen.findByText(/not been scanned/)).toBeTruthy();
  });

  it("says when the search failed", async () => {
    openProject(1);
    serve({ "search.query": () => answer({ code: "PRJ-201" }, 404) });
    render(() => <QuickSearch />);
    openSearch();
    type("zzz");
    expect(await screen.findByText("The search failed.")).toBeTruthy();
  });

  it("speaks German", async () => {
    setLanguage("de");
    shown();
    type("cart");
    expect(await screen.findByText(/Treffer/)).toBeTruthy();
    expect(within(screen.getByRole("listbox")).getByText("Typen")).toBeTruthy();
  });

  it("does not copy over a selection in the field, and copies with Cmd+C", async () => {
    const writeText = await withClipboard();
    (input() as HTMLInputElement).setSelectionRange(0, 2);
    fireEvent.keyDown(input(), { key: "c", ctrlKey: true });
    expect(writeText).not.toHaveBeenCalled();
    (input() as HTMLInputElement).setSelectionRange(1, 1);
    fireEvent.keyDown(input(), { key: "c", metaKey: true });
    expect(writeText).toHaveBeenCalledWith("Shop.Cart");
    vi.unstubAllGlobals();
  });

  it("gives the focus back when it closes", async () => {
    const button = document.createElement("button");
    document.body.append(button);
    button.focus();
    shown();
    expect(document.activeElement).toBe(input());
    fireEvent.keyDown(input(), { key: "Escape" });
    await waitFor(() => expect(document.activeElement).toBe(button));
    button.remove();
  });

  it("opens with Ctrl+K from a field and keeps the text when it is open already", async () => {
    shown();
    closeSearch();
    const other = document.createElement("input");
    document.body.append(other);
    other.focus();
    fireEvent.keyDown(other, { key: "k", ctrlKey: true });
    expect(await screen.findByRole("dialog")).toBeTruthy();
    type("cart");
    await screen.findAllByRole("option");
    fireEvent.keyDown(input(), { key: "k", ctrlKey: true });
    expect((input() as HTMLInputElement).value).toBe("cart");
    expect(screen.getAllByRole("option")).toHaveLength(2);
    other.remove();
  });

  it("opens from the search field of the top bar", async () => {
    openProject(1);
    render(() => (
      <>
        <SearchField />
        <QuickSearch />
      </>
    ));
    fireEvent.click(screen.getByRole("button", { name: /Ctrl K/ }));
    expect(await screen.findByRole("dialog")).toBeTruthy();
  });

  it("moves the choice up, goes back a chip with Shift+Tab and opens a hit by click", async () => {
    shown();
    type("cart");
    await screen.findAllByRole("option");
    fireEvent.keyDown(input(), { key: "ArrowDown" });
    fireEvent.keyDown(input(), { key: "ArrowUp" });
    expect(screen.getAllByRole("option")[0]?.getAttribute("aria-selected")).toBe("true");
    fireEvent.keyDown(input(), { key: "Tab", shiftKey: true });
    expect(
      screen.getByRole("button", { name: "@ all projects" }).getAttribute("aria-pressed"),
    ).toBe("true");
    fireEvent.keyDown(input(), { key: "Tab" });
    fireEvent.click(await screen.findByText("AddItem", { selector: "[class*=label]" }));
    expect((pendingFocus() as TypeFocus | null)?.member).toBe(9);
  });

  it("drops the answer of an earlier search that arrives late", async () => {
    openProject(1);
    let release: (value: Response) => void = () => undefined;
    render(() => <QuickSearch />);
    openSearch();
    await waitFor(() => expect(fetchMock).toHaveBeenCalled());
    fetchMock
      .mockReset()
      .mockImplementationOnce(() => new Promise<Response>((resolve) => (release = resolve)))
      .mockImplementationOnce(() =>
        Promise.resolve(answer({ files: [], snapshot: 1, hits: [ADD] })),
      );
    type("a");
    type("ad");
    await screen.findByRole("option", { name: /AddItem/ });
    release(answer({ files: [], snapshot: 1, hits: [CART] }));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.queryByText("Cart", { selector: "[class*=label]" })).toBeNull();
    expect(screen.getAllByRole("option")).toHaveLength(1);
  });

  it("forgets the time of an earlier search when a search fails", async () => {
    shown();
    type("cart");
    await screen.findByText(/hits/);
    serve({ "search.query": () => answer({ code: "PRJ-201" }, 404) });
    type("carts");
    expect(await screen.findByText("The search failed.")).toBeTruthy();
    expect(screen.queryByText(/hits/)).toBeNull();
  });

  it("says the hints in German", async () => {
    setLanguage("de");
    shown([]);
    expect(screen.getByText(/Namen eingeben/)).toBeTruthy();
    type("zzz");
    expect(await screen.findByText("Keine Treffer.")).toBeTruthy();
    serve({ "search.query": () => answer({ code: "PRJ-201" }, 404) });
    type("zzzz");
    expect(await screen.findByText("Die Suche ist fehlgeschlagen.")).toBeTruthy();
  });

  it("lists the files after the symbols and opens the first type of a file with Enter", async () => {
    openProject(1);
    const file = { path: "src/Cart.cs", loc: 232, first_type: 4, project: 1, project_name: "shop" };
    serve({ "search.query": () => answer({ snapshot: 1, hits: [CART], files: [file] }) });
    render(() => <QuickSearch />);
    openSearch();
    type("f:cart");
    const options = await screen.findAllByRole("option");
    expect(options).toHaveLength(1);
    expect(options[0]?.textContent).toContain("src/Cart.cs");
    expect(options[0]?.textContent).toContain("232 lines of code");
    fireEvent.keyDown(input(), { key: "Enter" });
    expect(pendingFocus()).toEqual({ type: 4, member: null, kind: null });
    expect(currentPath()).toBe("/explorer");
  });

  it("asks all projects for @ and switches to the project of the hit it opens", async () => {
    openProject(1);
    const other = { ...CART, id: 77, project: 2, project_name: "billing" };
    serve({ "search.query": () => answer({ snapshot: 1, hits: [other], files: [] }) });
    render(() => <QuickSearch />);
    openSearch();
    type("@cart");
    const option = await screen.findByRole("option");
    expect(option.textContent).toContain("billing · Shop.Cart");
    const body = fetchMock.mock.calls
      .filter(([path]) => String(path).endsWith("search.query"))
      .map(([, init]) => JSON.parse((init as RequestInit).body as string));
    expect(body.at(-1)).toMatchObject({ query: "cart", all_projects: true });
    fireEvent.keyDown(input(), { key: "Enter" });
    expect(activeProject()).toBe(2);
    expect((pendingFocus() as TypeFocus | null)?.type).toBe(77);
  });
});

const KEPT: AnswerHit = {
  project: 1,
  project_name: "shop",
  qualified_name: "Shop.Cart.Total",
  path: "src/Cart.cs",
  output: "explanation",
  language: "en",
  snippet: "sums the \u0001prices\u0002 of <b>all</b> items",
  outdated: true,
  target: { id: 9, parent: 4, kind: "method" },
};
const AI_STATUS = { enabled: true, ready: true, cached_answers: 1 };

/** Renders the search of a project with a kept explanation; `status` is the answer of the AI
 * status, a refusal for a caller without the right. */
function withKept(status: () => Response) {
  openProject(1);
  serve({
    "explain_ai.status": status,
    "search.query": () => answer({ files: [], snapshot: 1, hits: [], explanations: [KEPT] }),
  });
  render(() => <QuickSearch />);
  openSearch();
}

describe("the filter Explanations", () => {
  it("asks for the kept explanations in the language of the app and shows them as text", async () => {
    withKept(() => answer(AI_STATUS));
    type("e: prices");
    const row = await screen.findByRole("option");
    expect(bodyOf("search.query")).toMatchObject({
      query: "prices",
      explanations: true,
      explanation_language: "en",
    });
    expect(within(row).getByText("Shop.Cart.Total")).toBeTruthy();
    expect(within(row).getByText("Explanation")).toBeTruthy();
    expect(within(row).getByText("Outdated")).toBeTruthy();
    expect(within(row).getByText("prices").tagName).toBe("MARK");
    expect(row.textContent).toContain("<b>all</b>");
    expect(row.querySelector("b")).toBeNull();
  });

  it("opens the symbol of an outdated explanation in the explorer", async () => {
    withKept(() => answer(AI_STATUS));
    type("e: prices");
    fireEvent.click(await screen.findByRole("option"));
    expect(pendingFocus()).toEqual({ type: 4, member: 9, kind: "method" });
    expect(currentPath()).toBe("/explorer");
  });

  it("does not ask for explanations in any other filter", async () => {
    withKept(() => answer(AI_STATUS));
    type("prices");
    await waitFor(() => expect(bodyOf("search.query").explanations).toBe(false));
  });

  it("is greyed out with its reason for a caller without the right", async () => {
    withKept(() => answer({ code: "AUTH-301" }, 403));
    const chip = await screen.findByRole("button", { name: /Explanations/ });
    await waitFor(() => expect((chip as HTMLButtonElement).disabled).toBe(true));
    expect(chip.getAttribute("title")).toBe("Needs the right to use the AI explanation");
  });
});
