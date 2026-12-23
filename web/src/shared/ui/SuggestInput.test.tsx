import { createSignal } from "solid-js";
import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { movedTo, SuggestInput } from "./SuggestInput";

const NAMES = ["feature/scaffold", "main", "release"];
const UNSORTED = ["release", "Main", "feature/scaffold"];
const DOWN = "ArrowDown";

/** Renders the field and answers the field, the texts of the open list and the last pick. */
function setup(suggestions: () => readonly string[], value?: string) {
  const picks: string[] = [];
  render(() => (
    <SuggestInput suggestions={suggestions()} value={value} onPick={(pick) => picks.push(pick)} />
  ));
  return {
    field: screen.getByRole("combobox"),
    texts: () => screen.queryAllByRole("option").map((entry) => entry.textContent),
    marked: () => screen.queryAllByRole("option").find((entry) => entry.ariaSelected === "true"),
    picks,
  };
}

/** Presses a key `times` times on the element. */
function press(element: Element, key: string, times = 1) {
  for (let count = 0; count < times; count++) fireEvent.keyDown(element, { key });
}

describe("SuggestInput", () => {
  it("offers all suggestions although the field already holds one of them", () => {
    const { field, texts } = setup(() => NAMES, "feature/scaffold");
    fireEvent.click(field);
    expect(texts()).toEqual(NAMES);
  });

  it("lists the suggestions alphabetically", () => {
    const { field, texts } = setup(() => UNSORTED);
    fireEvent.click(field);
    expect(texts()).toEqual(["feature/scaffold", "Main", "release"]);
  });

  it("hands a pick on and closes the list", () => {
    const { field, texts, picks } = setup(() => NAMES, "main");
    fireEvent.click(field);
    fireEvent.click(screen.getByText("release"));
    expect(picks).toEqual(["release"]);
    expect(texts()).toEqual([]);
  });

  it("opens with the arrow key", () => {
    const { field, texts } = setup(() => NAMES);
    expect(texts()).toEqual([]);
    press(field, DOWN);
    expect(texts()).toEqual(NAMES);
  });

  it("marks an entry with the arrows, picks it with Enter and closes with Esc", () => {
    const { field, texts, marked, picks } = setup(() => NAMES);
    press(field, DOWN, 3);
    press(field, "ArrowUp");
    expect(marked()?.textContent).toBe("main");
    expect(field.getAttribute("aria-activedescendant")).toBe(marked()?.id);
    press(field, "Enter");
    expect(picks).toEqual(["main"]);
    expect(texts()).toEqual([]);
    press(field, DOWN);
    expect(texts()).toEqual(NAMES);
    press(document.body, "Escape");
    expect(texts()).toEqual([]);
  });

  it("leaves Enter alone while no entry is marked", () => {
    const { field } = setup(() => NAMES);
    fireEvent.click(field);
    expect(fireEvent.keyDown(field, { key: "Enter" })).toBe(true);
  });

  it("keeps the marked position inside the list", () => {
    expect(movedTo(-1, DOWN, 3)).toBe(0);
    expect(movedTo(2, DOWN, 3)).toBe(2);
    expect(movedTo(0, "ArrowUp", 3)).toBe(0);
  });

  it("forgets the marked entry when the user types on, so Enter keeps the typed text", () => {
    const { field, picks } = setup(() => NAMES);
    press(field, DOWN);
    fireEvent.input(field, { target: { value: "ma" } });
    press(field, "Enter");
    expect(picks).toEqual([]);
  });

  it("marks nothing when the list gets shorter than the marked position", () => {
    const [names, setNames] = createSignal(NAMES);
    const { field, marked } = setup(names);
    press(field, DOWN, NAMES.length);
    expect(marked()?.textContent).toBe("release");
    setNames(["main"]);
    expect(marked()).toBeUndefined();
  });
});
