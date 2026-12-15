import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { navigate } from "../../app/router";
import { openProject } from "../../shared/project/active";
import { answer, serve, useServerSession } from "../../tests/commands";
import { requestFocus } from "../../shared/navigation/navigation";
import { useSearchShortcut } from "./keys";
import { QuickSearch } from "./QuickSearch";
import { SearchField } from "./SearchField";
import { closeSearch, focusSearch, openAdvancedSearch, searchOpen, searchText } from "./search";
import type { Hit } from "./types";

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

useServerSession();
afterEach(() => {
  closeSearch();
  requestFocus(null);
  navigate("/");
});

function shown() {
  openProject(1);
  serve({ "search.query": () => answer({ files: [], snapshot: 1, hits: [CART] }) });
  render(() => {
    useSearchShortcut(focusSearch, openAdvancedSearch);
    return (
      <>
        <SearchField />
        <QuickSearch />
      </>
    );
  });
}

const field = () => screen.getByRole("combobox");
const type = (text: string) => fireEvent.input(field(), { target: { value: text } });

describe("the search field of the top bar", () => {
  it("is an input that lists the hits right under it", async () => {
    shown();
    type("cart");
    const list = await screen.findByRole("listbox");
    await waitFor(() => expect(within(list).getByText("Types")).toBeTruthy());
    expect(searchOpen()).toBe(false);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("opens the overlay with the same text by the button Advanced search", async () => {
    shown();
    type("cart");
    await screen.findByRole("listbox");
    fireEvent.click(screen.getByRole("button", { name: "Advanced search" }));
    expect(await screen.findByRole("dialog")).toBeTruthy();
    expect(searchText()).toBe("cart");
  });

  it("shows the button Advanced search beside an empty field and opens the overlay", async () => {
    shown();
    type("");
    expect(screen.queryByRole("listbox")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Advanced search" }));
    expect(await screen.findByRole("dialog")).toBeTruthy();
    expect(searchText()).toBe("");
  });

  it("takes the focus with Ctrl+K and opens the overlay with Ctrl+Shift+K", async () => {
    shown();
    fireEvent.keyDown(document.body, { key: "k", ctrlKey: true });
    expect(document.activeElement).toBe(field());
    expect(searchOpen()).toBe(false);
    fireEvent.keyDown(document.body, { key: "k", ctrlKey: true, shiftKey: true });
    await waitFor(() => expect(searchOpen()).toBe(true));
  });

  it("opens the chosen hit with Enter and empties the field", async () => {
    shown();
    type("cart");
    await waitFor(() =>
      expect(within(screen.getByRole("listbox")).getByText("Types")).toBeTruthy(),
    );
    fireEvent.keyDown(field(), { key: "Enter" });
    await waitFor(() => expect(searchText()).toBe(""));
  });
});
